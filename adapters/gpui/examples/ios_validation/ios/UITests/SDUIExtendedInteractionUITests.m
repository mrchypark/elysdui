#import <XCTest/XCTest.h>
#import <math.h>

@interface SDUIExtendedInteractionUITests : XCTestCase
@property(nonatomic) XCUIApplication *app;
@end

@implementation SDUIExtendedInteractionUITests

- (void)setUp {
    self.continueAfterFailure = NO;
    self.app = [[XCUIApplication alloc] initWithBundleIdentifier:@"dev.elysdui.gpui.validation"];
    if ([self isIPad]) {
        self.app.launchEnvironment = @{ @"SDUI_VALIDATION_MODE": @"dashboard", @"SDUI_DEBUG_A11Y": @"1" };
        [self.app launch];
        // Deliver real device changes after the new process is listening. A
        // pre-launch rotation can leave UIDevice.orientation unknown at startup.
        XCUIDevice.sharedDevice.orientation = UIDeviceOrientationPortrait;
        XCUIDevice.sharedDevice.orientation = UIDeviceOrientationLandscapeLeft;
        [self restoreSystemWindowToFullScreen:[self state]];
        [self assertPhysicalOrientationLandscape:YES state:[self stateAfter:^BOOL(NSDictionary *candidate) {
            return [self isPhysicalOrientationState:candidate landscape:YES];
        }]];
    } else {
        self.app.launchEnvironment = @{ @"SDUI_VALIDATION_MODE": @"dashboard", @"SDUI_DEBUG_A11Y": @"1", @"SDUI_VALIDATION_ORIENTATION": @"landscape" };
        [self.app launch];
        XCUIDevice.sharedDevice.orientation = UIDeviceOrientationLandscapeLeft;
        NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
            return [candidate[@"ios_geometry"][@"requested_orientation"] isEqual:@"landscape"]
                && [candidate[@"ios_geometry"][@"request_error"] isEqual:NSNull.null]
                && [candidate[@"viewport"][@"width"] doubleValue] > [candidate[@"viewport"][@"height"] doubleValue];
        }];
        XCTAssertEqualObjects(state[@"ios_geometry"][@"requested_orientation"], @"landscape");
        XCTAssertEqualObjects(state[@"ios_geometry"][@"request_error"], NSNull.null);
        XCTAssertGreaterThan([state[@"viewport"][@"width"] doubleValue], [state[@"viewport"][@"height"] doubleValue]);
    }
}

- (void)tearDown {
    if (self.testRun.failureCount > 0 && self.app.state != XCUIApplicationStateNotRunning) {
        XCTAttachment *state = [XCTAttachment attachmentWithString:self.app.staticTexts[@"sdui.validation.state"].value ?: @"missing state"];
        state.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:state];
        NSLog(@"SDUI_DASHBOARD_DEBUG %@", self.app.staticTexts[@"sdui.validation.state"].value);
    }
    if (self.app.state != XCUIApplicationStateNotRunning) [self.app terminate];
    if ([self isIPad]) {
        self.app.launchEnvironment = @{ @"SDUI_VALIDATION_MODE": @"dashboard", @"SDUI_DEBUG_A11Y": @"1" };
        [self.app launch];
        XCUIDevice.sharedDevice.orientation = UIDeviceOrientationLandscapeLeft;
        XCUIDevice.sharedDevice.orientation = UIDeviceOrientationPortrait;
        [self assertPhysicalOrientationLandscape:NO state:[self stateAfter:^BOOL(NSDictionary *candidate) {
            return [self isPhysicalOrientationState:candidate landscape:NO];
        }]];
    } else {
        self.app.launchEnvironment = @{ @"SDUI_VALIDATION_MODE": @"dashboard", @"SDUI_DEBUG_A11Y": @"1", @"SDUI_VALIDATION_ORIENTATION": @"portrait" };
        [self.app launch];
        XCUIDevice.sharedDevice.orientation = UIDeviceOrientationPortrait;
        NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
            return [candidate[@"ios_geometry"][@"requested_orientation"] isEqual:@"portrait"]
                && [candidate[@"ios_geometry"][@"request_error"] isEqual:NSNull.null]
                && [candidate[@"viewport"][@"height"] doubleValue] > [candidate[@"viewport"][@"width"] doubleValue];
        }];
        XCTAssertEqualObjects(state[@"ios_geometry"][@"requested_orientation"], @"portrait");
        XCTAssertEqualObjects(state[@"ios_geometry"][@"request_error"], NSNull.null);
        XCTAssertGreaterThan([state[@"viewport"][@"height"] doubleValue], [state[@"viewport"][@"width"] doubleValue]);
        XCTAssertEqual(XCUIDevice.sharedDevice.orientation, UIDeviceOrientationPortrait);
    }
    [self.app terminate];
    [super tearDown];
}

- (BOOL)isIPad {
    return UIDevice.currentDevice.userInterfaceIdiom == UIUserInterfaceIdiomPad;
}

- (BOOL)isPhysicalOrientationState:(NSDictionary *)state landscape:(BOOL)landscape {
    NSDictionary *geometry = state[@"ios_geometry"];
    NSDictionary *viewport = state[@"viewport"];
    CGFloat width = [viewport[@"width"] doubleValue];
    CGFloat height = [viewport[@"height"] doubleValue];
    NSInteger expected = landscape ? 3 : 1;
    return geometry[@"requested_orientation"] == NSNull.null
        && geometry[@"request_error"] == NSNull.null
        && [geometry[@"interface_orientation"] integerValue] == expected
        && [geometry[@"device_orientation"] integerValue] == expected
        && ((width > height) == landscape)
        && [self geometry:geometry matchesViewport:viewport];
}

- (BOOL)geometry:(NSDictionary *)geometry matchesViewport:(NSDictionary *)viewport {
    CGFloat width = [viewport[@"width"] doubleValue];
    CGFloat height = [viewport[@"height"] doubleValue];
    return width > 0 && height > 0
        && fabs([geometry[@"window_width"] doubleValue] - width) < 1
        && fabs([geometry[@"window_height"] doubleValue] - height) < 1
        && fabs([geometry[@"root_width"] doubleValue] - width) < 1
        && fabs([geometry[@"root_height"] doubleValue] - height) < 1
        && fabs([geometry[@"effective_width"] doubleValue] - width) < 1
        && fabs([geometry[@"effective_height"] doubleValue] - height) < 1;
}

- (void)assertPhysicalOrientationLandscape:(BOOL)landscape state:(NSDictionary *)state {
    XCTAssertTrue([self isPhysicalOrientationState:state landscape:landscape]);
    XCTAssertEqualObjects(state[@"ios_geometry"][@"requested_orientation"], NSNull.null);
    XCTAssertEqualObjects(state[@"ios_geometry"][@"request_error"], NSNull.null);
}

- (void)dragSystemWindowToFrame:(CGRect)targetFrame {
    // shortcut: XCTest has no dedicated iPad scene-resize API; use the real system grip until one is exposed.
    CGRect frame = [self systemWindowFrameInState:[self state]];
    // UIKit scene coordinates and XCTest's app frame can differ after iPadOS
    // repositions a window. Use the real screen frame and system coordinates.
    XCUIApplication *system = [[XCUIApplication alloc] initWithBundleIdentifier:@"com.apple.springboard"];
    XCUICoordinate *origin = [system coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    BOOL expandLeadingEdge = CGRectGetMinX(frame) > CGRectGetMinX(targetFrame) + 1;
    CGFloat startX = expandLeadingEdge ? CGRectGetMinX(frame) + 1 : CGRectGetMaxX(frame) - 1;
    CGFloat endX = expandLeadingEdge ? CGRectGetMinX(targetFrame) + 1 : CGRectGetMaxX(targetFrame) - 1;
    XCUICoordinate *grip = [origin coordinateWithOffset:CGVectorMake(startX, CGRectGetMaxY(frame) - 1)];
    XCUICoordinate *target = [origin coordinateWithOffset:CGVectorMake(endX, CGRectGetMaxY(targetFrame) - 1)];
    [grip pressForDuration:0.1 thenDragToCoordinate:target];
}

- (CGRect)systemWindowFrameInState:(NSDictionary *)state {
    NSDictionary *frame = state[@"ios_geometry"][@"screen_frame"];
    XCTAssertNotNil(frame);
    return CGRectMake([frame[@"x"] doubleValue], [frame[@"y"] doubleValue],
                      [frame[@"width"] doubleValue], [frame[@"height"] doubleValue]);
}

- (void)restoreSystemWindowToFullScreen:(NSDictionary *)state {
    CGRect frame = [self systemWindowFrameInState:state];
    if (fabs(CGRectGetWidth(frame) - [state[@"ios_geometry"][@"screen_width"] doubleValue]) < 1) return;
    // Coordinates come from the captured compact and expanded iPadOS window controls.
    XCUIApplication *system = [[XCUIApplication alloc] initWithBundleIdentifier:@"com.apple.springboard"];
    XCUICoordinate *origin = [system coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    [[origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(frame) + 52., CGRectGetMinY(frame) + 54.)] tap];
    [[origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(frame) + 105., CGRectGetMinY(frame) + 54.)] tap];
}

- (void)attachState:(NSDictionary *)state screenshotNamed:(NSString *)name {
    XCTAttachment *stateAttachment = [XCTAttachment attachmentWithString:state.description];
    stateAttachment.name = [name stringByAppendingString:@" state"];
    stateAttachment.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:stateAttachment];
    XCTAttachment *screenshot = [XCTAttachment attachmentWithScreenshot:XCUIScreen.mainScreen.screenshot];
    screenshot.name = [name stringByAppendingString:@" screenshot"];
    screenshot.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:screenshot];
}

- (NSDictionary *)state {
    XCUIElement *label = self.app.staticTexts[@"sdui.validation.state"];
    XCTAssertTrue([label waitForExistenceWithTimeout:10]);
    NSError *error;
    NSDictionary *state = [NSJSONSerialization JSONObjectWithData:[label.value dataUsingEncoding:NSUTF8StringEncoding]
                                                           options:0
                                                             error:&error];
    XCTAssertNil(error);
    XCTAssertTrue([state isKindOfClass:NSDictionary.class]);
    NSString *expectedBuild = NSProcessInfo.processInfo.environment[@"SDUI_EXPECTED_BUILD_ID"];
    if (expectedBuild.length) XCTAssertEqualObjects(state[@"build_id"], expectedBuild);
    return state;
}

- (NSDictionary *)stateAfter:(BOOL (^)(NSDictionary *state))condition {
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:5];
    NSDictionary *state;
    do {
        state = [self state];
        if (condition(state)) return state;
        [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.05]];
    } while (deadline.timeIntervalSinceNow > 0);
    return state;
}

- (NSDictionary *)tile:(NSString *)key inState:(NSDictionary *)state {
    for (NSDictionary *tile in state[@"scene_state"][@"tiles"]) {
        if ([tile[@"key"] isEqual:key]) return tile;
    }
    XCTFail(@"Missing dashboard tile %@", key);
    return nil;
}

- (BOOL)requireInteractiveGrid {
    if (self.app.frame.size.width < 560.0) {
        XCTSkip(@"DashboardGrid intentionally uses its grip-free stacked layout below 560 pt.");
        return NO;
    }
    return YES;
}

- (XCUIElement *)elementWithLabel:(NSString *)label {
    XCUIElement *element = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", label]].firstMatch;
    XCTAssertTrue([element waitForExistenceWithTimeout:5], @"Missing accessibility element %@", label);
    return element;
}

- (XCUICoordinate *)centerOfElement:(XCUIElement *)element {
    CGRect frame = element.frame;
    XCTAssertTrue(CGRectContainsRect(self.app.frame, frame), @"Accessibility element is outside the app frame: %@", element);
    return [[self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)]
        coordinateWithOffset:CGVectorMake(CGRectGetMidX(frame), CGRectGetMidY(frame))];
}

- (void)testNativeDashboardMoveChangesReportedTileGeometry {
    if (![self requireInteractiveGrid]) return;
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"scene_rendered"] boolValue]; }];
    NSDictionary *initial = [self tile:@"summary" inState:state];
    XCUIElement *move = [self elementWithLabel:@"Move dashboard tile summary"];
    XCUIElement *target = [self elementWithLabel:@"Move dashboard tile health"];
    XCTAssertTrue(move.isHittable);
    [[self centerOfElement:move] pressForDuration:0.25 thenDragToCoordinate:[self centerOfElement:target]];
    state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *scene = candidate[@"scene_state"];
        NSDictionary *summary = [self tile:@"summary" inState:candidate];
        return [scene[@"changes"] count] > 0
            && (![summary[@"x"] isEqual:initial[@"x"]] || ![summary[@"y"] isEqual:initial[@"y"]]);
    }];
    NSDictionary *summary = [self tile:@"summary" inState:state];
    XCTAssertGreaterThan([state[@"scene_state"][@"changes"] count], 0U);
    XCTAssertTrue(![summary[@"x"] isEqual:initial[@"x"]] || ![summary[@"y"] isEqual:initial[@"y"]]);
}

- (void)testNativeDashboardNarrowLayoutHasNoDragGrips {
    if ([self isIPad]) {
        NSDictionary *wide = [self stateAfter:^BOOL(NSDictionary *candidate) {
            return [candidate[@"scene_rendered"] boolValue]
                && [self geometry:candidate[@"ios_geometry"] matchesViewport:candidate[@"viewport"]];
        }];
        CGRect originalFrame = [self systemWindowFrameInState:wide];
        [self dragSystemWindowToFrame:CGRectMake(
            CGRectGetMinX(originalFrame), CGRectGetMinY(originalFrame), 520., CGRectGetHeight(originalFrame)
        )];
        NSDictionary *narrow = [self stateAfter:^BOOL(NSDictionary *candidate) {
            return [self geometry:candidate[@"ios_geometry"] matchesViewport:candidate[@"viewport"]]
                && [candidate[@"viewport"][@"width"] doubleValue] < 560.;
        }];
        [self attachState:narrow screenshotNamed:@"dashboard-narrow-window"];
        XCUIElement *move = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Move dashboard tile summary"]].firstMatch;
        XCUIElement *resize = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Resize dashboard tile summary"]].firstMatch;
        BOOL narrowHasMoveGrip = move.exists;
        BOOL narrowHasResizeGrip = resize.exists;

        // Restore before assertions so a failure cannot leave the isolated iPad resource narrow.
        // The leading-edge drag left the centered narrow window unchanged in
        // the captured system UI. Reveal its compact controls first, then tap
        // the expanded green control to return to full screen.
        [self restoreSystemWindowToFullScreen:narrow];
        NSDictionary *restored = [self stateAfter:^BOOL(NSDictionary *candidate) {
            return [self geometry:candidate[@"ios_geometry"] matchesViewport:candidate[@"viewport"]]
                && fabs([candidate[@"viewport"][@"width"] doubleValue] - CGRectGetWidth(originalFrame)) < 1
                && fabs([candidate[@"viewport"][@"height"] doubleValue] - CGRectGetHeight(originalFrame)) < 1;
        }];
        [self attachState:restored screenshotNamed:@"dashboard-restored-window"];

        XCTAssertLessThan([narrow[@"viewport"][@"width"] doubleValue], 560.);
        XCTAssertTrue([self geometry:narrow[@"ios_geometry"] matchesViewport:narrow[@"viewport"]]);
        XCTAssertEqual([narrow[@"scene_state"][@"tiles"] count], 2U);
        XCTAssertFalse(narrowHasMoveGrip);
        XCTAssertFalse(narrowHasResizeGrip);
        XCTAssertEqualWithAccuracy([restored[@"viewport"][@"width"] doubleValue], CGRectGetWidth(originalFrame), 1.);
        XCTAssertEqualWithAccuracy([restored[@"viewport"][@"height"] doubleValue], CGRectGetHeight(originalFrame), 1.);
        return;
    }

    [self.app terminate];
    self.app.launchEnvironment = @{ @"SDUI_VALIDATION_MODE": @"dashboard", @"SDUI_DEBUG_A11Y": @"1", @"SDUI_VALIDATION_ORIENTATION": @"portrait" };
    [self.app launch];
    XCUIDevice.sharedDevice.orientation = UIDeviceOrientationPortrait;
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_geometry"][@"requested_orientation"] isEqual:@"portrait"]
            && [candidate[@"ios_geometry"][@"request_error"] isEqual:NSNull.null]
            && [candidate[@"viewport"][@"height"] doubleValue] > [candidate[@"viewport"][@"width"] doubleValue];
    }];
    XCTAssertEqualObjects(state[@"ios_geometry"][@"requested_orientation"], @"portrait");
    XCTAssertEqualObjects(state[@"ios_geometry"][@"request_error"], NSNull.null);
    if ([state[@"viewport"][@"width"] doubleValue] >= 560) {
        XCTSkip(@"This device's portrait viewport remains wider than the stacked-layout threshold.");
    }
    XCTAssertEqual([state[@"scene_state"][@"tiles"] count], 2U);
    XCUIElement *move = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Move dashboard tile summary"]].firstMatch;
    XCUIElement *resize = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Resize dashboard tile summary"]].firstMatch;
    XCTAssertFalse(move.exists);
    XCTAssertFalse(resize.exists);
}

- (void)testNativeDashboardResizeChangesReportedTileGeometry {
    if (![self requireInteractiveGrid]) return;
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"scene_rendered"] boolValue]; }];
    NSDictionary *initial = [self tile:@"summary" inState:state];
    XCUIElement *resize = [self elementWithLabel:@"Resize dashboard tile summary"];
    XCUIElement *tile = [self elementWithLabel:@"Dashboard tile summary"];
    XCTAssertTrue(resize.isHittable);
    CGRect tileFrame = tile.frame;
    CGFloat x = CGRectGetMaxX(tileFrame) + CGRectGetWidth(tileFrame) / 4.0;
    CGFloat y = CGRectGetMidY(resize.frame);
    XCTAssertTrue(CGRectContainsPoint(self.app.frame, CGPointMake(x, y)));
    XCUICoordinate *target = [[self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)] coordinateWithOffset:CGVectorMake(x, y)];
    [[self centerOfElement:resize] pressForDuration:0.25 thenDragToCoordinate:target];
    state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *scene = candidate[@"scene_state"];
        NSDictionary *summary = [self tile:@"summary" inState:candidate];
        return [scene[@"changes"] count] > 0
            && (![summary[@"width"] isEqual:initial[@"width"]] || ![summary[@"height"] isEqual:initial[@"height"]]);
    }];
    NSDictionary *summary = [self tile:@"summary" inState:state];
    XCTAssertGreaterThan([state[@"scene_state"][@"changes"] count], 0U);
    XCTAssertTrue(![summary[@"width"] isEqual:initial[@"width"]] || ![summary[@"height"] isEqual:initial[@"height"]]);
}

@end
