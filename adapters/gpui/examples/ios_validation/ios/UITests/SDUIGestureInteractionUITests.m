#import <XCTest/XCTest.h>
#import <UIKit/UIKit.h>
#import <math.h>
#import <string.h>

@interface SDUIGestureInteractionUITests : XCTestCase
@property(nonatomic) XCUIApplication *app;
@end

@implementation SDUIGestureInteractionUITests

- (void)setUp {
    self.continueAfterFailure = NO;
    self.app = [[XCUIApplication alloc] initWithBundleIdentifier:@"dev.elysdui.gpui.validation"];
}

- (void)launchWithEnvironment:(NSDictionary<NSString *, NSString *> *)environment {
    if (self.app.state != XCUIApplicationStateNotRunning) [self.app terminate];
    self.app.launchEnvironment = environment;
    [self.app launch];
}

- (NSDictionary *)state {
    XCUIElement *label = self.app.staticTexts[@"sdui.validation.state"];
    XCTAssertTrue([label waitForExistenceWithTimeout:10]);
    NSError *error = nil;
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
    return [self stateAfter:condition timeout:8];
}

- (NSDictionary *)stateAfter:(BOOL (^)(NSDictionary *state))condition timeout:(NSTimeInterval)timeout {
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:timeout];
    NSDictionary *state = nil;
    do {
        state = [self state];
        if (condition(state)) return state;
        [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.05]];
    } while (deadline.timeIntervalSinceNow > 0);
    return state;
}

- (NSDictionary *)requiredBounds:(NSString *)identifier inState:(NSDictionary *)state {
    NSDictionary *bounds = state[@"bounds"][identifier];
    XCTAssertTrue([bounds isKindOfClass:NSDictionary.class], @"Missing reported bounds for %@", identifier);
    return bounds;
}

- (CGRect)rectForBounds:(NSDictionary *)bounds {
    return CGRectMake([bounds[@"x"] doubleValue], [bounds[@"y"] doubleValue],
                      [bounds[@"width"] doubleValue], [bounds[@"height"] doubleValue]);
}

- (XCUICoordinate *)coordinateAt:(CGPoint)point {
    return [[self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)]
        coordinateWithOffset:CGVectorMake(point.x, point.y)];
}

- (void)dragFrom:(CGPoint)start to:(CGPoint)end {
    [[self coordinateAt:start] pressForDuration:0 thenDragToCoordinate:[self coordinateAt:end]];
}

- (NSString *)profileEditorPropsWithEditableCaller:(BOOL)editable {
    NSString *caller = editable
        ? @"Caller editable text stays selected while its parent scrolls."
        : @"Caller readonly text stays selected while its parent scrolls.";
    NSMutableArray<NSDictionary *> *fields = [@[
        @{ @"name": @"leading-0", @"label": @"Leading field 0", @"value": @"Leading content 0" },
        @{ @"name": @"leading-1", @"label": @"Leading field 1", @"value": @"Leading content 1" },
        @{ @"name": @"leading-2", @"label": @"Leading field 2", @"value": @"Leading content 2" },
        @{ @"name": @"caller", @"label": @"Caller", @"value": caller,
           @"type": @"textarea", @"rows": @3,
           @"readonly": editable ? @NO : @YES, @"inputMode": editable ? @"none" : @"text" },
        @{ @"name": @"scroll-owner", @"label": @"Unrelated scroll row", @"type": @"checkbox",
           @"value": @"scroll-owner", @"checked": @NO },
    ] mutableCopy];
    for (NSUInteger index = 0; index < 12; index++) {
        [fields addObject:@{ @"name": [NSString stringWithFormat:@"trailing-%lu", (unsigned long)index],
                             @"label": [NSString stringWithFormat:@"Trailing field %lu", (unsigned long)index],
                             @"value": @"Content keeps the profile editor scrollable." }];
    }
    NSDictionary *props = @{ @"editorLabel": @"Profile selection ownership",
                             @"actionLabel": @"Save selection ownership", @"fields": fields };
    NSData *data = [NSJSONSerialization dataWithJSONObject:props options:0 error:nil];
    XCTAssertNotNil(data);
    NSDictionary *decoded = [NSJSONSerialization JSONObjectWithData:data options:0 error:nil];
    NSNumber *readonly = decoded[@"fields"][3][@"readonly"];
    XCTAssertEqual(CFGetTypeID((__bridge CFTypeRef)readonly), CFBooleanGetTypeID());
    XCTAssertEqual(readonly.boolValue, !editable);
    return [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
}

- (NSDictionary *)launchScrollableProfileEditorWithEditableCaller:(BOOL)editable {
    [self launchWithEnvironment:@{
        @"SDUI_SELECTION_DIAGNOSTICS": @"1",
        @"SDUI_DEBUG_A11Y": @"1",
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"account/ProfileEditor",
        @"SDUI_INPUT_PROPS": [self profileEditorPropsWithEditableCaller:editable],
    }];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *bounds = candidate[@"bounds"][@"settings-input"];
        NSDictionary *a11y = candidate[@"a11y_debug"];
        id tree = a11y[@"tree"];
        return [candidate[@"error"] isEqual:NSNull.null]
            && [bounds isKindOfClass:NSDictionary.class]
            && [bounds[@"width"] doubleValue] > 0.0
            && [bounds[@"height"] doubleValue] > 0.0
            && [a11y[@"active"] boolValue]
            && [a11y[@"frame_count"] integerValue] >= 2
            && (tree != nil && tree != NSNull.null);
    } timeout:30];
    NSDictionary *bounds = state[@"bounds"][@"settings-input"];
    NSDictionary *a11y = state[@"a11y_debug"];
    BOOL ready = [state[@"error"] isEqual:NSNull.null]
        && [bounds isKindOfClass:NSDictionary.class]
        && [bounds[@"width"] doubleValue] > 0.0
        && [bounds[@"height"] doubleValue] > 0.0
        && [a11y[@"active"] boolValue]
        && [a11y[@"frame_count"] integerValue] >= 2
        && a11y[@"tree"] != nil && a11y[@"tree"] != NSNull.null;
    if (!ready) {
        [self attachState:state name:@"profile-editor-ownership-launch-not-ready"];
    }
    XCTAssertEqualObjects(state[@"error"], NSNull.null,
                          @"The ProfileEditor ownership fixture must load without a validation error.");
    XCTAssertTrue(ready, @"The ProfileEditor ownership fixture must publish laid-out, active accessibility state before gesture queries.");
    return state;
}

- (XCUIElement *)elementWithLabel:(NSString *)label {
    return [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", label]].firstMatch;
}

- (XCUIElement *)textEntryWithLabel:(NSString *)label {
    NSPredicate *match = [NSPredicate predicateWithFormat:
        @"(label == %@ OR identifier == %@) AND (elementType == %d OR elementType == %d OR elementType == %d OR elementType == %d OR elementType == %d)",
        label, label, XCUIElementTypeTextField, XCUIElementTypeSecureTextField,
        XCUIElementTypeTextView, XCUIElementTypeSearchField, XCUIElementTypeOther];
    return [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:match].firstMatch;
}

- (NSDictionary *)selectCallerWord:(XCUIElement *)caller {
    XCTAssertTrue([caller waitForExistenceWithTimeout:5]);
    XCTAssertTrue(caller.isHittable);
    [caller tap];
    NSDictionary *focused = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *input = candidate[@"ios_input"];
        NSDictionary *tree = candidate[@"a11y_debug"][@"tree"];
        id key = tree[@"gpui_focus"];
        NSDictionary *node = [key isKindOfClass:NSString.class] ? tree[@"nodes"][key] : nil;
        return [input[@"proxy_first_responder"] boolValue]
            && [input[@"selected_range"] isKindOfClass:NSDictionary.class]
            && [node[@"aria"][@"label"] isEqual:@"Caller"];
    }];
    [self attachState:focused name:@"caller-selection-initial-tap-state"];
    XCTAssertTrue([focused[@"ios_input"][@"proxy_first_responder"] boolValue]);
    NSDictionary *focusTree = focused[@"a11y_debug"][@"tree"];
    id focusKey = focusTree[@"gpui_focus"];
    NSDictionary *focusNode = [focusKey isKindOfClass:NSString.class] ? focusTree[@"nodes"][focusKey] : nil;
    XCTAssertEqualObjects(focusNode[@"aria"][@"label"], @"Caller");
    [[[caller coordinateWithNormalizedOffset:CGVectorMake(0, 0)]
        coordinateWithOffset:CGVectorMake(32., 20.)] doubleTap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *input = candidate[@"ios_input"];
        return [input[@"selected_range"][@"length"] integerValue] == 6;
    }];
    if ([selected[@"ios_input"][@"selected_range"][@"length"] integerValue] != 6) {
        [self attachState:selected name:@"caller-selection-initial-word-failure-state"];
        XCTAttachment *frame = [XCTAttachment attachmentWithString:
            [NSString stringWithFormat:@"caller.frame=%@ selected_range=%@ ios_input=%@",
             NSStringFromCGRect(caller.frame), selected[@"ios_input"][@"selected_range"],
             selected[@"ios_input"]]];
        frame.name = @"caller-selection-initial-word-failure-frame";
        frame.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:frame];
    }
    XCTAssertEqual([selected[@"ios_input"][@"selected_range"][@"length"] integerValue], 6,
                   @"Double-tapping Caller must select the six-code-unit word before held-selection assertions.");
    return selected;
}

- (NSDictionary *)moveParentToMidScrollWithCaller:(XCUIElement *)caller {
    NSDictionary *ready = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"scroll"][@"max_y"] doubleValue] > 160.0;
    }];
    CGFloat maxY = [ready[@"scroll"][@"max_y"] doubleValue];
    XCTAssertGreaterThan(maxY, 160.0, @"The fixture must provide real parent scroll room.");
    CGFloat top = [ready[@"scroll"][@"top"] doubleValue];
    CGFloat height = [ready[@"scroll"][@"height"] doubleValue];
    CGFloat left = [ready[@"scroll"][@"left"] doubleValue];
    CGFloat width = [ready[@"scroll"][@"width"] doubleValue];
    CGPoint start = CGPointMake(left + width * 0.5, top + height * 0.75);
    CGPoint end = CGPointMake(start.x, start.y - 120.0);
    // Position the fixture without flinging Caller behind the fixed header.
    [[self coordinateAt:start] pressForDuration:0 thenDragToCoordinate:[self coordinateAt:end]
        withVelocity:XCUIGestureVelocitySlow thenHoldForDuration:0.3];
    __block CGFloat previous = NAN;
    __block NSUInteger stable = 0;
    NSDictionary *midScroll = [self stateAfter:^BOOL(NSDictionary *candidate) {
        CGFloat y = [candidate[@"scroll"][@"y"] doubleValue];
        CGFloat max = [candidate[@"scroll"][@"max_y"] doubleValue];
        stable = isfinite(previous) && fabs(previous - y) <= 0.5 ? stable + 1 : 0;
        previous = y;
        return stable >= 2 && y < -20.0 && y > -max + 20.0;
    }];
    CGFloat y = [midScroll[@"scroll"][@"y"] doubleValue];
    XCTAssertLessThan(y, -20.0, @"The unclaimed upward drag must move the parent to a negative offset.");
    XCTAssertGreaterThan(y, -[midScroll[@"scroll"][@"max_y"] doubleValue] + 20.0,
                         @"The parent must retain room for a downward drag.");
    XCTAssertTrue(caller.isHittable, @"Caller must remain visible after positioning the parent scroll.");
    CGRect viewport = CGRectIntersection(self.app.frame, CGRectMake(
        [midScroll[@"scroll"][@"left"] doubleValue], [midScroll[@"scroll"][@"top"] doubleValue],
        [midScroll[@"scroll"][@"width"] doubleValue], [midScroll[@"scroll"][@"height"] doubleValue]));
    XCTAttachment *position = [XCTAttachment attachmentWithString:[NSString stringWithFormat:
        @"Caller=%@ viewport=%@ scroll=%@", NSStringFromCGRect(caller.frame), NSStringFromCGRect(viewport), midScroll[@"scroll"]]];
    position.name = @"caller-visible-before-held-selection";
    position.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:position];
    XCTAssertTrue(CGRectContainsRect(viewport, caller.frame),
                  @"The complete Caller control must be inside the real scroll viewport before word selection.");
    return midScroll;
}

- (void)testHeldGestureOutsideReadonlyCallerScrollsParentWithoutChangingSelectionOrActivatingRow {
    [self launchScrollableProfileEditorWithEditableCaller:NO];
    NSDictionary *ready = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"scroll"][@"max_y"] doubleValue] > 0.0;
    }];
    XCTAssertGreaterThan([ready[@"scroll"][@"max_y"] doubleValue], 0.0,
                         @"The fixture must require real parent scrolling.");
    XCUIElement *caller = [self textEntryWithLabel:@"Caller"];
    NSDictionary *selected = [self selectCallerWord:caller];
    XCTAssertEqualObjects(caller.value, @"Caller readonly text stays selected while its parent scrolls.");
    NSDictionary *selectionBefore = selected[@"ios_input"][@"selected_range"];
    CGFloat scrollBefore = [selected[@"scroll"][@"y"] doubleValue];
    XCUIElement *row = [self elementWithLabel:@"Unrelated scroll row"];
    XCTAssertTrue([row waitForExistenceWithTimeout:3]);
    XCTAssertTrue(row.isHittable);

    XCUICoordinate *start = [row coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.5)];
    XCUICoordinate *end = [[self.app coordinateWithNormalizedOffset:CGVectorMake(0.5, 0)]
        coordinateWithOffset:CGVectorMake(0, 36.)];
    [start pressForDuration:0.6 thenDragToCoordinate:end];
    NSDictionary *scrolled = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"scroll"][@"y"] doubleValue] < scrollBefore - 20.0;
    }];

    XCTAssertLessThan([scrolled[@"scroll"][@"y"] doubleValue], scrollBefore - 20.0,
                         @"The outside held gesture must move the real parent scroll offset.");
    XCTAssertEqualObjects(scrolled[@"ios_input"][@"selected_range"], selectionBefore,
                          @"A hold that starts outside Caller belongs to the parent scroll, not its selection.");
    XCTAssertEqualObjects(scrolled[@"ios_input"][@"text"], @"Caller");
    XCTAssertEqualObjects(caller.value, @"Caller readonly text stays selected while its parent scrolls.");
    XCTAssertEqual([scrolled[@"events"] count], 0U,
                   @"Dragging an unrelated press-sensitive row must not activate it.");
    [self attachState:scrolled name:@"readonly-selection-outside-hold-scrolls-parent"];
}

- (void)testHeldReadonlyCallerSelectionExtendsBeyondControlWithoutMovingParentAfterRelease {
    [self launchScrollableProfileEditorWithEditableCaller:NO];
    XCUIElement *caller = [self textEntryWithLabel:@"Caller"];
    [self moveParentToMidScrollWithCaller:caller];
    NSDictionary *selected = [self selectCallerWord:caller];
    XCTAssertEqualObjects(caller.value, @"Caller readonly text stays selected while its parent scrolls.");
    NSUInteger initialLength = [selected[@"ios_input"][@"selected_range"][@"length"] unsignedIntegerValue];
    CGFloat scrollBefore = [selected[@"scroll"][@"y"] doubleValue];
    CGRect frame = caller.frame;
    XCUICoordinate *start = [[caller coordinateWithNormalizedOffset:CGVectorMake(0, 0)]
        coordinateWithOffset:CGVectorMake(32., 20.)];
    XCUICoordinate *end = [[caller coordinateWithNormalizedOffset:CGVectorMake(1, 1)]
        coordinateWithOffset:CGVectorMake(-18., 96.)];
    XCTAssertTrue(CGRectContainsPoint(self.app.frame,
        CGPointMake(CGRectGetMaxX(frame) - 18., CGRectGetMaxY(frame) + 96.)));
    [start pressForDuration:0.6 thenDragToCoordinate:end];
    NSDictionary *extended = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"][@"selected_range"][@"length"] unsignedIntegerValue] > initialLength;
    }];
    XCTAssertEqualWithAccuracy([extended[@"scroll"][@"y"] doubleValue], scrollBefore, 0.5,
                               @"A held Caller selection must stay local instead of scrolling its parent.");
    XCTAssertEqual([extended[@"events"] count], 0U);

    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.6]];
    NSDictionary *settled = [self state];
    XCTAssertEqualWithAccuracy([settled[@"scroll"][@"y"] doubleValue], scrollBefore, 0.5,
                               @"Release and momentum must not move the parent after a local held selection.");
    XCTAssertGreaterThan([settled[@"ios_input"][@"selected_range"][@"length"] unsignedIntegerValue], initialLength);
    XCTAssertEqualObjects(caller.value, @"Caller readonly text stays selected while its parent scrolls.");
    [self attachState:settled name:@"readonly-selection-held-beyond-control"];
}

- (void)testHeldGestureOutsideInputModeNoneCallerStillScrollsParentWithoutChangingSelection {
    [self launchScrollableProfileEditorWithEditableCaller:YES];
    XCUIElement *caller = [self textEntryWithLabel:@"Caller"];
    NSDictionary *selected = [self selectCallerWord:caller];
    XCTAssertEqualObjects(caller.value, @"Caller editable text stays selected while its parent scrolls.");
    XCTAssertTrue([selected[@"ios_input"][@"editable"] boolValue]);
    XCTAssertTrue([selected[@"ios_input"][@"suppressed_keyboard"] boolValue]);
    NSDictionary *selectionBefore = selected[@"ios_input"][@"selected_range"];
    CGFloat scrollBefore = [selected[@"scroll"][@"y"] doubleValue];
    XCUIElement *row = [self elementWithLabel:@"Unrelated scroll row"];
    XCTAssertTrue([row waitForExistenceWithTimeout:3]);
    XCTAssertTrue(row.isHittable);

    XCUICoordinate *start = [row coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.5)];
    XCUICoordinate *end = [[self.app coordinateWithNormalizedOffset:CGVectorMake(0.5, 0)]
        coordinateWithOffset:CGVectorMake(0, 36.)];
    [start pressForDuration:0.6 thenDragToCoordinate:end];
    NSDictionary *scrolled = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"scroll"][@"y"] doubleValue] < scrollBefore - 20.0;
    }];

    XCTAssertLessThan([scrolled[@"scroll"][@"y"] doubleValue], scrollBefore - 20.0);
    XCTAssertEqualObjects(scrolled[@"ios_input"][@"selected_range"], selectionBefore);
    XCTAssertEqualObjects(scrolled[@"ios_input"][@"text"], @"Caller editable text stays selected while its parent scrolls.");
    XCTAssertEqualObjects(caller.value, @"Caller editable text stays selected while its parent scrolls.");
    XCTAssertTrue([scrolled[@"ios_input"][@"editable"] boolValue]);
    XCTAssertEqual([scrolled[@"events"] count], 0U,
                   @"The unrelated row must not activate while the editable input-mode-none caller stays selected.");
    [self attachState:scrolled name:@"input-mode-none-selection-outside-hold-scrolls-parent"];
}

- (void)testHeldInputModeNoneCallerSelectionExtendsBeyondControlWithoutMovingParentAfterRelease {
    [self launchScrollableProfileEditorWithEditableCaller:YES];
    XCUIElement *caller = [self textEntryWithLabel:@"Caller"];
    [self moveParentToMidScrollWithCaller:caller];
    NSDictionary *selected = [self selectCallerWord:caller];
    XCTAssertEqualObjects(caller.value, @"Caller editable text stays selected while its parent scrolls.");
    XCTAssertTrue([selected[@"ios_input"][@"editable"] boolValue]);
    NSUInteger initialLength = [selected[@"ios_input"][@"selected_range"][@"length"] unsignedIntegerValue];
    CGFloat scrollBefore = [selected[@"scroll"][@"y"] doubleValue];
    CGRect frame = caller.frame;
    XCUICoordinate *start = [[caller coordinateWithNormalizedOffset:CGVectorMake(0, 0)]
        coordinateWithOffset:CGVectorMake(32., 20.)];
    XCUICoordinate *end = [[caller coordinateWithNormalizedOffset:CGVectorMake(1, 1)]
        coordinateWithOffset:CGVectorMake(-18., 96.)];
    XCTAssertTrue(CGRectContainsPoint(self.app.frame,
        CGPointMake(CGRectGetMaxX(frame) - 18., CGRectGetMaxY(frame) + 96.)));
    [start pressForDuration:0.6 thenDragToCoordinate:end];
    NSDictionary *extended = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"][@"selected_range"][@"length"] unsignedIntegerValue] > initialLength;
    }];
    XCTAssertEqualWithAccuracy([extended[@"scroll"][@"y"] doubleValue], scrollBefore, 0.5);
    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.6]];
    NSDictionary *settled = [self state];
    XCTAssertEqualWithAccuracy([settled[@"scroll"][@"y"] doubleValue], scrollBefore, 0.5);
    XCTAssertGreaterThan([settled[@"ios_input"][@"selected_range"][@"length"] unsignedIntegerValue], initialLength);
    XCTAssertTrue([settled[@"ios_input"][@"editable"] boolValue]);
    XCTAssertEqualObjects(settled[@"ios_input"][@"text"], @"Caller editable text stays selected while its parent scrolls.");
    XCTAssertEqualObjects(caller.value, @"Caller editable text stays selected while its parent scrolls.");
    XCTAssertEqual([settled[@"events"] count], 0U);
    [self attachState:settled name:@"input-mode-none-selection-held-beyond-control"];
}

- (void)attachState:(NSDictionary *)state name:(NSString *)name {
    XCTAttachment *attachment = [XCTAttachment attachmentWithString:state.description];
    attachment.name = name;
    attachment.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:attachment];
}

- (void)attachScreenshot:(XCUIScreenshot *)screenshot name:(NSString *)name {
    XCTAttachment *attachment = [XCTAttachment attachmentWithScreenshot:screenshot];
    attachment.name = name;
    attachment.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:attachment];
}

- (NSData *)ownedRGBAForScreenshot:(XCUIScreenshot *)screenshot toPointRect:(CGRect)rect {
    UIImage *image = screenshot.image;
    CGFloat scaleX = CGImageGetWidth(image.CGImage) / CGRectGetWidth(self.app.frame);
    CGFloat scaleY = CGImageGetHeight(image.CGImage) / CGRectGetHeight(self.app.frame);
    CGRect pixels = CGRectIntegral(CGRectApplyAffineTransform(rect, CGAffineTransformMakeScale(scaleX, scaleY)));
    pixels = CGRectIntersection(pixels, CGRectMake(0, 0, CGImageGetWidth(image.CGImage), CGImageGetHeight(image.CGImage)));
    XCTAssertFalse(CGRectIsEmpty(pixels), @"Gesture ROI must intersect the screenshot.");
    CGImageRef crop = CGImageCreateWithImageInRect(image.CGImage, pixels);
    size_t width = CGImageGetWidth(crop);
    size_t height = CGImageGetHeight(crop);
    NSMutableData *rgba = [NSMutableData dataWithLength:width * height * 4];
    CGColorSpaceRef colorSpace = CGColorSpaceCreateDeviceRGB();
    CGContextRef context = CGBitmapContextCreate(rgba.mutableBytes, width, height, 8, width * 4,
                                                 colorSpace,
                                                 kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big);
    CGColorSpaceRelease(colorSpace);
    XCTAssertNotEqual(context, NULL);
    CGContextSetBlendMode(context, kCGBlendModeCopy);
    CGContextDrawImage(context, CGRectMake(0, 0, width, height), crop);
    CGContextRelease(context);
    CGImageRelease(crop);
    return rgba;
}

- (NSUInteger)changedPixelsFromOwnedRGBA:(NSData *)before to:(NSData *)after {
    XCTAssertEqual(before.length, after.length);
    const uint8_t *left = before.bytes;
    const uint8_t *right = after.bytes;
    NSUInteger changed = 0;
    for (NSUInteger index = 0; index < before.length; index += 4) {
        if (memcmp(left + index, right + index, 4) != 0) changed++;
    }
    return changed;
}

- (void)testOneFingerPanMovesImageViewerPixelsWithoutMovingTheRoot {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"catalogue-review",
        @"SDUI_FIXTURE_NAME": @"media/ImageViewer",
    }];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"fixture_name"] isEqual:@"media/ImageViewer"]
            && [candidate[@"bounds"][@"root"] isKindOfClass:NSDictionary.class]
            && [candidate[@"bounds"][@"fixture"] isKindOfClass:NSDictionary.class]
            && [candidate[@"media_pending"] integerValue] == 0
            && candidate[@"error"] == NSNull.null;
    }];
    NSDictionary *rootBefore = [self requiredBounds:@"root" inState:state];
    NSDictionary *fixture = [self requiredBounds:@"fixture" inState:state];
    CGRect roi = [self rectForBounds:fixture];
    XCTAssertTrue(CGRectContainsRect(self.app.frame, roi));

    XCUIElement *zoom = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Zoom in"]].firstMatch;
    XCTAssertTrue([zoom waitForExistenceWithTimeout:8]);
    [zoom tap];
    [zoom tap];
    [zoom tap];
    state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"media_pending"] integerValue] == 0 && candidate[@"error"] == NSNull.null;
    }];

    XCUIScreenshot *before = self.app.screenshot;
    [self attachState:state name:@"image-pan-before-state"];
    [self attachScreenshot:before name:@"image-pan-before"];
    NSData *beforeROI = [self ownedRGBAForScreenshot:before toPointRect:roi];
    XCUIScreenshot *baseline = self.app.screenshot;
    NSData *baselineROI = [self ownedRGBAForScreenshot:baseline toPointRect:roi];
    XCTAssertEqual([self changedPixelsFromOwnedRGBA:beforeROI to:baselineROI], 0U,
                   @"The ImageViewer ROI must settle before the pan is measured.");
    CGPoint start = CGPointMake(CGRectGetMidX(roi), CGRectGetMidY(roi));
    CGPoint end = CGPointMake(start.x - MIN(72.0, CGRectGetWidth(roi) / 4.0), start.y);
    [self dragFrom:start to:end];
    state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"media_pending"] integerValue] == 0;
    }];
    XCUIScreenshot *after = self.app.screenshot;
    [self attachState:state name:@"image-pan-after-state"];
    [self attachScreenshot:after name:@"image-pan-after"];

    XCTAssertEqualObjects([self requiredBounds:@"root" inState:state], rootBefore,
                          @"The pan must transform image content, not move the SDUI root.");
    NSData *afterROI = [self ownedRGBAForScreenshot:after toPointRect:roi];
    NSUInteger changed = [self changedPixelsFromOwnedRGBA:beforeROI to:afterROI];
    NSUInteger pixels = beforeROI.length / 4;
    XCTAssertGreaterThan(changed, pixels / 100,
                         @"A one-finger pan must visibly move ImageViewer content inside a stable root.");
}

- (void)testOneFingerPanChangesCanvasViewportWithoutMovingTheHost {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"canvas/InfiniteCanvas",
        @"SDUI_INPUT_PROPS": @"{\"canvasScene\":{\"width\":360,\"height\":320,\"view\":{\"x\":0,\"y\":0,\"zoom\":1},\"shapes\":[{\"id\":\"marker\",\"name\":\"Pan marker\",\"type\":\"rectangle\",\"text\":\"Pan marker\",\"x\":160,\"y\":120,\"w\":120,\"h\":80,\"hue\":5}]}}",
    }];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"bounds"][@"settings-input"] isKindOfClass:NSDictionary.class];
    }];
    NSDictionary *hostBefore = [self requiredBounds:@"settings-input" inState:state];
    CGRect host = [self rectForBounds:hostBefore];
    XCTAssertTrue(CGRectContainsRect(self.app.frame, host));
    XCUIScreenshot *before = self.app.screenshot;
    [self attachState:state name:@"canvas-pan-before-state"];
    [self attachScreenshot:before name:@"canvas-pan-before"];

    // Keep the pan outside the seeded marker, so this remains a plane gesture.
    CGPoint start = CGPointMake(CGRectGetMinX(host) + CGRectGetWidth(host) * 0.75,
                               CGRectGetMinY(host) + CGRectGetHeight(host) * 0.75);
    CGPoint end = CGPointMake(start.x - MIN(60.0, CGRectGetWidth(host) / 4.0),
                               start.y - MIN(36.0, CGRectGetHeight(host) / 5.0));
    [self dragFrom:start to:end];
    state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *viewport = candidate[@"values"][@"settings-input"];
        return [viewport isKindOfClass:NSDictionary.class]
            && fabs([viewport[@"x"] doubleValue]) > 1.0
            && fabs([viewport[@"y"] doubleValue]) > 1.0;
    }];

    NSDictionary *viewport = state[@"values"][@"settings-input"];
    XCUIScreenshot *after = self.app.screenshot;
    [self attachState:state name:@"canvas-pan-after-state"];
    [self attachScreenshot:after name:@"canvas-pan-after"];
    XCTAssertNotNil(viewport, @"The production canvas viewport callback must report the pan.");
    XCTAssertGreaterThan(fabs([viewport[@"x"] doubleValue]), 1.0);
    XCTAssertGreaterThan(fabs([viewport[@"y"] doubleValue]), 1.0);
    XCTAssertEqualWithAccuracy([viewport[@"zoom"] doubleValue], 1.0, 0.001);
    XCTAssertEqualObjects([self requiredBounds:@"settings-input" inState:state], hostBefore,
                          @"The pan must transform canvas coordinates, not move its SDUI host.");
}

@end
