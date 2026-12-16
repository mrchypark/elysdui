#import <XCTest/XCTest.h>
#import <UIKit/UIKit.h>

@interface SDUIValidationUITests : XCTestCase
@property(nonatomic) XCUIApplication *app;
@end

@implementation SDUIValidationUITests

- (void)setUp {
    self.continueAfterFailure = NO;
    XCUIDevice.sharedDevice.orientation = UIDeviceOrientationPortrait;
    self.app = [[XCUIApplication alloc] initWithBundleIdentifier:@"dev.elysdui.gpui.validation"];
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"controls" }];
}

- (void)tearDown {
    if (self.testRun.failureCount > 0 && self.app.state != XCUIApplicationStateNotRunning) {
        XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
        screen.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:screen];
        NSString *value = self.app.staticTexts[@"sdui.validation.state"].value;
        if (value) {
            XCTAttachment *state = [XCTAttachment attachmentWithString:value];
            state.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:state];
        }
    }
    [super tearDown];
}

- (XCUIElement *)textEntryWithLabel:(NSString *)label {
    NSPredicate *match = [NSPredicate predicateWithFormat:
        @"(label == %@ OR identifier == %@) AND (elementType == %d OR elementType == %d OR elementType == %d OR elementType == %d OR elementType == %d)",
        label, label, XCUIElementTypeTextField, XCUIElementTypeSecureTextField,
        XCUIElementTypeTextView, XCUIElementTypeSearchField, XCUIElementTypeOther];
    return [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:match].firstMatch;
}

- (void)launchWithEnvironment:(NSDictionary<NSString *, NSString *> *)environment {
    if (self.app.state != XCUIApplicationStateNotRunning) {
        [self.app terminate];
    }
    self.app.launchEnvironment = environment;
    [self.app launch];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"input_registration_ready"] boolValue];
    }];
    XCTAssertTrue([state[@"input_registration_ready"] boolValue], @"The validation root must complete its input-registration frame before a touch.");
}

- (NSDictionary *)state {
    XCUIElement *label = self.app.staticTexts[@"sdui.validation.state"];
    XCTAssertTrue([label waitForExistenceWithTimeout:10]);
    NSString *json = label.value;
    XCTAssertNotNil(json);
    NSError *error;
    NSDictionary *state = [NSJSONSerialization JSONObjectWithData:[json dataUsingEncoding:NSUTF8StringEncoding]
                                                           options:0
                                                             error:&error];
    XCTAssertNil(error);
    XCTAssertTrue([state isKindOfClass:NSDictionary.class]);
    NSString *expectedBuild = NSProcessInfo.processInfo.environment[@"SDUI_EXPECTED_BUILD_ID"];
    if (expectedBuild.length) XCTAssertEqualObjects(state[@"build_id"], expectedBuild, @"The installed native app must match the candidate under test.");
    return state;
}

- (NSDictionary *)stateAfter:(BOOL (^)(NSDictionary *state))condition {
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:5];
    NSDictionary *state;
    do {
        state = [self state];
        if (condition(state)) {
            return state;
        }
        [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.05]];
    } while ([deadline timeIntervalSinceNow] > 0);
    return state;
}

- (NSData *)rgbaForScreenshot:(XCUIScreenshot *)screenshot {
    CGImageRef image = screenshot.image.CGImage;
    XCTAssertNotEqual(image, NULL);
    size_t width = CGImageGetWidth(image);
    size_t height = CGImageGetHeight(image);
    XCTAssertGreaterThan(width, 0U);
    XCTAssertGreaterThan(height, 0U);
    NSMutableData *rgba = [NSMutableData dataWithLength:width * height * 4];
    CGColorSpaceRef colorSpace = CGColorSpaceCreateDeviceRGB();
    CGContextRef context = CGBitmapContextCreate(rgba.mutableBytes, width, height, 8, width * 4,
        colorSpace, kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big);
    CGColorSpaceRelease(colorSpace);
    XCTAssertNotEqual(context, NULL);
    CGContextSetBlendMode(context, kCGBlendModeCopy);
    CGContextDrawImage(context, CGRectMake(0, 0, width, height), image);
    CGContextRelease(context);
    return rgba;
}

- (NSUInteger)pixelsInRect:(CGRect)rect screenshot:(XCUIScreenshot *)screenshot matching:(BOOL (^)(uint8_t red, uint8_t green, uint8_t blue, uint8_t alpha))matches {
    CGImageRef image = screenshot.image.CGImage;
    CGFloat scaleX = CGImageGetWidth(image) / CGRectGetWidth(self.app.frame);
    CGFloat scaleY = CGImageGetHeight(image) / CGRectGetHeight(self.app.frame);
    CGRect pixels = CGRectIntegral(CGRectApplyAffineTransform(rect, CGAffineTransformMakeScale(scaleX, scaleY)));
    pixels = CGRectIntersection(pixels, CGRectMake(0, 0, CGImageGetWidth(image), CGImageGetHeight(image)));
    XCTAssertFalse(CGRectIsEmpty(pixels), @"The pixel assertion must sample visible content.");
    NSData *rgba = [self rgbaForScreenshot:screenshot];
    const uint8_t *bytes = rgba.bytes;
    size_t width = CGImageGetWidth(image);
    NSUInteger count = 0;
    for (NSUInteger y = CGRectGetMinY(pixels); y < CGRectGetMaxY(pixels); y++) {
        for (NSUInteger x = CGRectGetMinX(pixels); x < CGRectGetMaxX(pixels); x++) {
            const uint8_t *pixel = bytes + ((y * width + x) * 4);
            if (matches(pixel[0], pixel[1], pixel[2], pixel[3])) count++;
        }
    }
    return count;
}

- (NSUInteger)darkPixelsInRect:(CGRect)rect screenshot:(XCUIScreenshot *)screenshot {
    return [self pixelsInRect:rect screenshot:screenshot matching:^BOOL(uint8_t red, uint8_t green, uint8_t blue, uint8_t alpha) {
        return alpha > 240 && red + green + blue < 540;
    }];
}

- (NSUInteger)coloredPixelsInRect:(CGRect)rect screenshot:(XCUIScreenshot *)screenshot {
    return [self pixelsInRect:rect screenshot:screenshot matching:^BOOL(uint8_t red, uint8_t green, uint8_t blue, uint8_t alpha) {
        uint8_t maximum = MAX(red, MAX(green, blue));
        uint8_t minimum = MIN(red, MIN(green, blue));
        return alpha > 240 && maximum - minimum >= 32;
    }];
}

- (CGFloat)visibleBottomForState:(NSDictionary *)state {
    CGFloat bottom = MIN(self.app.frame.size.height, [state[@"viewport"][@"height"] doubleValue]);
    if ([state[@"keyboard_visible"] isKindOfClass:NSNumber.class] && [state[@"keyboard_visible"] boolValue] && [state[@"keyboard"] isKindOfClass:NSDictionary.class]) {
        NSNumber *keyboardTop = state[@"keyboard"][@"y"];
        if (keyboardTop) {
            bottom = MIN(bottom, keyboardTop.doubleValue);
        }
    }
    return bottom;
}

- (void)revealNativeTableElement:(XCUIElement *)element inTable:(XCUIElement *)table {
    XCTAssertTrue([element waitForExistenceWithTimeout:5]);
    [self revealRootGutterElement:element];
    for (NSUInteger attempt = 0; attempt < 12; attempt++) {
        NSDictionary *state = [self state];
        CGRect root = CGRectMake([state[@"scroll"][@"left"] doubleValue],
            [state[@"scroll"][@"top"] doubleValue], [state[@"scroll"][@"width"] doubleValue],
            MAX(0.0, [self visibleBottomForState:state] - [state[@"scroll"][@"top"] doubleValue]));
        CGRect viewport = CGRectIntersection(CGRectIntersection(table.frame, root), self.app.frame);
        XCTAssertFalse(CGRectIsEmpty(viewport));
        CGRect frame = element.frame;
        CGFloat left = CGRectGetMinX(viewport);
        CGFloat right = CGRectGetMaxX(viewport);
        CGFloat center = CGRectGetMidX(frame);
        BOOL fits = CGRectGetWidth(frame) <= right - left - 20.0;
        BOOL positioned = fits ? CGRectGetMinX(frame) >= left - 0.5 && CGRectGetMaxX(frame) <= right + 0.5
            : center >= left && center <= right;
        NSLog(@"SDUI_TABLE_REVEAL attempt=%lu label=%@ frame=%@ viewport=%@ hit=%d rootY=%.2f",
            (unsigned long)attempt, element.label, NSStringFromCGRect(frame), NSStringFromCGRect(viewport), element.isHittable, [state[@"scroll"][@"y"] doubleValue]);
        if (positioned && element.isHittable) return;
        CGFloat shift = fits
            ? (CGRectGetMinX(frame) < left ? left - CGRectGetMinX(frame) : right - CGRectGetMaxX(frame))
            : CGRectGetMidX(viewport) - center;
        if (fabs(shift) < 1.0) break;
        CGFloat y = MIN(MAX(CGRectGetMidY(frame), CGRectGetMinY(viewport) + 12.0), CGRectGetMaxY(viewport) - 12.0);
        BOOL revealLeft = shift > 0.0;
        CGFloat distance = MIN(MAX(fabs(shift), 20.0), CGRectGetWidth(viewport) - 24.0);
        CGFloat from = revealLeft ? CGRectGetMinX(viewport) + 12.0 : CGRectGetMaxX(viewport) - 12.0;
        CGFloat to = revealLeft ? from + distance : from - distance;
        XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
        [[origin coordinateWithOffset:CGVectorMake(from, y)] pressForDuration:0.1
            thenDragToCoordinate:[origin coordinateWithOffset:CGVectorMake(to, y)]
            withVelocity:150.0 thenHoldForDuration:0.2];
        XCTAssertEqualWithAccuracy([[self state][@"scroll"][@"y"] doubleValue], [state[@"scroll"][@"y"] doubleValue], 1.0);
    }
    XCTAttachment *tree = [XCTAttachment attachmentWithString:self.app.debugDescription];
    tree.name = @"native-table-reveal-failed-tree";
    tree.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:tree];
    XCTFail(@"The native table element must be reachable inside its actual viewport: %@", element.label);
}

- (void)tapNode:(NSString *)nodeID {
    NSDictionary *bounds;
    for (NSUInteger attempt = 0; attempt < 8; attempt++) {
        NSDictionary *state = [self state];
        bounds = state[@"bounds"][nodeID];
        XCTAssertNotNil(bounds, @"Missing bounds for %@", nodeID);
        CGFloat y = [bounds[@"y"] doubleValue];
        CGFloat height = [bounds[@"height"] doubleValue];
        CGFloat top = [state[@"safe_area"][@"top"] doubleValue];
        if (y >= top && y + height <= [self visibleBottomForState:state]) {
            break;
        }
        if (y < top) {
            [self.app swipeDown];
        } else {
            [self.app swipeUp];
        }
    }
    CGFloat x = [bounds[@"x"] doubleValue] + [bounds[@"width"] doubleValue] / 2.0;
    CGFloat y = [bounds[@"y"] doubleValue] + [bounds[@"height"] doubleValue] / 2.0;
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    [[origin coordinateWithOffset:CGVectorMake(x, y)] tap];
}

- (XCUIElement *)firstHittable:(XCUIElementQuery *)query {
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:3];
    do {
        for (XCUIElement *element in query.allElementsBoundByIndex) {
            if (element.isHittable && CGRectIntersectsRect(element.frame, self.app.frame)) return element;
        }
        [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.05]];
    } while (deadline.timeIntervalSinceNow > 0);
    return nil;
}

- (XCUIElement *)visibleCopyMenuItem {
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:3];
    do {
        for (XCUIElement *item in self.app.menuItems.allElementsBoundByIndex) {
            NSString *identifier = item.identifier.lowercaseString;
            NSString *label = item.label;
            if ([identifier isEqualToString:@"copy"] || [identifier isEqualToString:@"copy:"] ||
                [label isEqualToString:@"Copy"] || [label isEqualToString:@"복사"]) {
                return item;
            }
        }
        [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.05]];
    } while (deadline.timeIntervalSinceNow > 0);
    return nil;
}

- (BOOL)visibleReadonlyMutationMenuItem {
    for (XCUIElement *item in self.app.menuItems.allElementsBoundByIndex) {
        NSString *identifier = item.identifier.lowercaseString;
        NSString *label = item.label;
        if ([identifier isEqualToString:@"cut"] || [identifier isEqualToString:@"cut:"] ||
            [identifier isEqualToString:@"paste"] || [identifier isEqualToString:@"paste:"] ||
            [label isEqualToString:@"Cut"] || [label isEqualToString:@"Paste"] ||
            [label isEqualToString:@"잘라내기"] || [label isEqualToString:@"붙여넣기"]) {
            return YES;
        }
    }
    return NO;
}

- (void)tapVisibleKey:(NSString *)label {
    for (NSUInteger attempt = 0; attempt < 4; attempt++) {
        NSPredicate *keyPredicate = [NSPredicate predicateWithFormat:@"identifier == %@ OR label == %@", label, label];
        XCUIElement *key = [self firstHittable:[[self.app descendantsMatchingType:XCUIElementTypeKey] matchingPredicate:keyPredicate]];
        if (!key.exists && [label isEqualToString:@"space"]) {
            key = [self firstHittable:[[self.app descendantsMatchingType:XCUIElementTypeKey] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @" "]]];
        }
        if (key) {
            [[key coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.5)] tap];
            return;
        }
        if (label.length == 1 && [@"ABCDEFGHIJKLMNOPQRSTUVWXYZ" containsString:label]) {
            XCUIElement *lower = self.app.keys[label.lowercaseString];
            XCUIElement *shift = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingIdentifier:@"shift"].firstMatch;
            if (lower.exists && shift.exists) { [shift tap]; continue; }
        }
        XCUIElement *roman = [[self.app descendantsMatchingType:XCUIElementTypeKey] matchingPredicate:[NSPredicate predicateWithFormat:@"label CONTAINS[c] %@", @"Roman keys"]].firstMatch;
        if (roman.exists) { [roman tap]; continue; }
        XCUIElement *nextKeyboard = [[self.app descendantsMatchingType:XCUIElementTypeButton] matchingPredicate:[NSPredicate predicateWithFormat:@"identifier == %@ OR label == %@", @"Next keyboard", @"Next keyboard"]].firstMatch;
        XCTAssertTrue([nextKeyboard waitForExistenceWithTimeout:1], @"No visible %@ key or keyboard-language control.", label);
        [nextKeyboard tap];
    }
    XCTFail(@"The visible keyboard did not expose %@.", label);
}

- (void)replaceFocusedText:(NSString *)text existingLength:(NSUInteger)existingLength {
    XCUIElement *deleteKey = [self firstHittable:[[self.app descendantsMatchingType:XCUIElementTypeKey] matchingPredicate:[NSPredicate predicateWithFormat:@"identifier == %@ OR label == %@", @"delete", @"삭제"]]];
    XCTAssertTrue([deleteKey waitForExistenceWithTimeout:3]);
    for (NSUInteger index = 0; index < existingLength; index++) {
        [deleteKey tap];
    }
    for (NSUInteger index = 0; index < text.length; index++) {
        NSString *character = [text substringWithRange:NSMakeRange(index, 1)];
        if ([[NSCharacterSet decimalDigitCharacterSet] characterIsMember:[character characterAtIndex:0]] || [character isEqualToString:@"-"]) {
            [self tapVisibleKey:@"more"];
            [self tapVisibleKey:character];
            [self tapVisibleKey:@"more"];
        } else {
            [self tapVisibleKey:character];
        }
    }
}

- (void)tapVisibleReturnKey {
    NSPredicate *predicate = [NSPredicate predicateWithFormat:@"identifier IN %@ OR label IN %@", @[@"Next:", @"Return", @"Return:", @"Go:", @"Done:", @"Search:", @"Send:"], @[@"return", @"next", @"Return", @"Return 키", @"다음", @"이동", @"완료", @"검색", @"보내기"]];
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:5];
    do {
        for (XCUIElement *key in [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:predicate].allElementsBoundByIndex) {
            CGRect frame = key.frame;
            if (frame.size.width > 0 && frame.size.height > 0 && CGRectContainsRect(self.app.frame,frame)) {
                [[[self.app coordinateWithNormalizedOffset:CGVectorMake(0,0)] coordinateWithOffset:CGVectorMake(CGRectGetMidX(frame),CGRectGetMidY(frame))] tap];
                return;
            }
        }
        [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.1]];
    } while (deadline.timeIntervalSinceNow > 0);
    XCTFail(@"The native keyboard must expose its Return/Next button.");
}

- (NSDictionary *)lastActionInState:(NSDictionary *)state {
    NSArray *actions = state[@"actions"];
    XCTAssertGreaterThan(actions.count, 0U);
    NSDictionary *action = actions.lastObject;
    XCTAssertTrue([action isKindOfClass:NSDictionary.class]);
    return action;
}

- (NSDictionary *)lastActionOrNilInState:(NSDictionary *)state {
    return [state[@"actions"] lastObject];
}

- (void)assertDefaultTraits:(NSDictionary *)input secure:(BOOL)secure {
    XCTAssertEqualObjects(input[@"secure"], @(secure));
    XCTAssertEqualObjects(input[@"keyboard_type"], @0);
    XCTAssertEqualObjects(input[@"return_key"], @0);
    XCTAssertEqualObjects(input[@"autocorrect"], @1);
    XCTAssertEqualObjects(input[@"autocapitalize"], @0);
    XCTAssertEqualObjects(input[@"spellcheck"], @1);
}

- (XCUIElement *)blueAccessibilityOption {
    return [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Blue"]].firstMatch;
}

- (void)tapBlueOption {
    XCUIElement *blue = [self blueAccessibilityOption];
    XCTAssertTrue([blue waitForExistenceWithTimeout:3]);
    [blue tap];
}

- (void)testSelectOptionsExposeAccessibilityLabels {
    [self tapNode:@"select"];
    XCTAssertTrue([[self blueAccessibilityOption] waitForExistenceWithTimeout:3], @"Visible Blue option must also be available to accessibility.");
}

- (void)testDisabledSelectOptionIsDisabledAndKeepsValue {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"forms/Select", @"SDUI_INPUT_PROPS": @"{\"label\":\"Choice\",\"value\":\"one\",\"options\":[{\"value\":\"one\",\"label\":\"One\"},{\"value\":\"locked\",\"label\":\"Unavailable\",\"disabled\":true}]}" }];
    [self tapNode:@"settings-input"];
    XCUIElement *option = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Unavailable"]].firstMatch;
    XCTAssertTrue([option waitForExistenceWithTimeout:3]);
    XCTAssertFalse(option.enabled);
    CGRect frame = option.frame;
    [[[self.app coordinateWithNormalizedOffset:CGVectorMake(0,0)] coordinateWithOffset:CGVectorMake(CGRectGetMidX(frame),CGRectGetMidY(frame))] tap];
    XCTAssertEqualObjects([self state][@"values"][@"settings-input"], @"one");
}

- (void)testKoreanKeyboardCompositionCommitsText {
    [self tapNode:@"name"];
    for (NSUInteger index = 0; index < 3; index++) {
        [self tapVisibleKey:@"delete"];
    }
    for (NSString *key in @[@"ㅎ", @"ㅏ", @"ㄴ", @"ㄱ", @"ㅡ", @"ㄹ", @"space"]) {
        [self tapVisibleKey:key];
    }
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"values"][@"name"] isEqual:@"한글 "];
    }];
    XCTAssertEqualObjects(state[@"values"][@"name"], @"한글 ");
}

- (void)testTextAndSecureInputUpdateReportedNodeValues {
    [self tapNode:@"name"];
    [self assertDefaultTraits:[self state][@"ios_input"] secure:NO];
    [self replaceFocusedText:@"grace" existingLength:3];
    NSDictionary *named = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"values"][@"name"] isEqual:@"grace"];
    }];
    XCTAssertEqualObjects(named[@"values"][@"name"], @"grace");

    [self tapNode:@"password"];
    [self assertDefaultTraits:[self state][@"ios_input"] secure:YES];
    [self replaceFocusedText:@"s3cret" existingLength:11];
    NSDictionary *password = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"values"][@"password"] isEqual:@"s3cret"];
    }];
    XCTAssertEqualObjects(password[@"values"][@"password"], @"s3cret");
}

- (void)testInputBehaviorNextAndPreviousUseNativeReturnKey {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-behavior" }];
    [self tapNode:@"first"];
    [self tapVisibleReturnKey];
    NSDictionary *focusedNext = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"focused_input"] isEqual:@"second"]; }];
    XCTAssertEqualObjects(focusedNext[@"focused_input"], @"second");
    [self tapVisibleKey:@"z"];
    NSDictionary *next = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"values"][@"second"] isEqual:@"bz"];
    }];
    XCTAssertEqualObjects(next[@"values"][@"second"], @"bz");

    [self tapVisibleReturnKey];
    NSDictionary *focusedPrevious = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"focused_input"] isEqual:@"first"]; }];
    XCTAssertEqualObjects(focusedPrevious[@"focused_input"], @"first");
    [self tapVisibleKey:@"q"];
    NSDictionary *previous = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"values"][@"first"] isEqual:@"aq"];
    }];
    XCTAssertEqualObjects(previous[@"values"][@"first"], @"aq");
}

- (void)testInputBehaviorEnforcesMaximumLengthAndConstraints {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-behavior" }];
    [self tapNode:@"first"];
    [self replaceFocusedText:@"abcd" existingLength:1];
    NSDictionary *limited = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"values"][@"first"] isEqual:@"abc"];
    }];
    XCTAssertEqualObjects(limited[@"values"][@"first"], @"abc");

    [self tapNode:@"invalid"];
    [self replaceFocusedText:@"bad" existingLength:3];
    NSUInteger actionsBefore = [[self state][@"actions"] count];
    [self tapNode:@"save"];
    NSDictionary *invalid = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"error"] isKindOfClass:NSString.class] && [state[@"error"] length] > 0;
    }];
    XCTAssertEqual([invalid[@"actions"] count], actionsBefore);
    XCTAssertGreaterThan([invalid[@"error"] length], 0U);

    [self tapNode:@"invalid"];
    [self replaceFocusedText:@"ABC" existingLength:3];
    [self tapNode:@"save"];
    NSDictionary *submitted = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[self lastActionOrNilInState:state][@"action"] isEqual:@"save"];
    }];
    NSDictionary *fields = [self lastActionInState:submitted][@"fields"];
    XCTAssertEqualObjects(fields[@"code"], @[@"ABC"]);
    XCTAssertEqualObjects(fields[@"token"], @[@"secret"]);
    XCTAssertEqualObjects(fields[@"hidden"], @[@"hidden"]);
    XCTAssertEqualObjects(fields[@"date"], @[@"2026-12-03"]);
    XCTAssertNil(submitted[@"bounds"][@"hidden-control"]);
}

- (void)testFilePickerCancellationDoesNotSubmitAFile {
    for (NSUInteger launch = 0; launch < 3; launch++) {
        [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"file-picker" }];
        NSUInteger actionsBefore = [[self state][@"actions"] count];
        [self.app.buttons[@"Select text files"] tap];
        XCUIElement *cancel = [[self.app descendantsMatchingType:XCUIElementTypeButton] matchingPredicate:[NSPredicate predicateWithFormat:@"label IN %@", @[@"Cancel", @"취소"]]].firstMatch;
        XCTAssertTrue([cancel waitForExistenceWithTimeout:15], @"The native document picker must expose cancellation.");
        [cancel tap];
        NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:3];
        while (cancel.exists && [deadline timeIntervalSinceNow] > 0) {
            [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.05]];
        }
        XCTAssertFalse(cancel.exists, @"Cancelling the document picker must return to the native host.");
        NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
            return [candidate[@"actions"] count] == actionsBefore;
        }];
        XCTAssertEqual([state[@"actions"] count], actionsBefore);
        XCTAssertEqualObjects(state[@"values"][@"file-input"], @[]);
    }
}

- (void)testDocumentSelectionImportsMultipleSandboxTextFiles {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"file-picker" }];
    [self.app.buttons[@"Select text files"] tap];
    XCUIElement *browse = [self.app.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label IN %@", @[@"Browse", @"둘러보기"]]].firstMatch;
    // iPhone uses a Browse tab; iPad can show the locations sidebar directly.
    if ([browse waitForExistenceWithTimeout:2]) [browse tap];
    XCUIElement *local = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label IN %@", @[@"On My iPhone", @"On My iPad", @"나의 iPhone", @"나의 iPad"]]].firstMatch;
    XCTAssertTrue([local waitForExistenceWithTimeout:10]);
    [local tap];
    XCUIElement *folder = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"SDUI Validation"]].firstMatch;
    XCTAssertTrue([folder waitForExistenceWithTimeout:10]);
    [folder tap];
    XCUIElement *file = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label BEGINSWITH %@", @"sdui-validation-one"]].firstMatch;
    XCTAssertTrue([file waitForExistenceWithTimeout:10]);
    [file tap];
    XCUIElement *second = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label BEGINSWITH %@", @"sdui-validation-two"]].firstMatch;
    XCTAssertTrue([second waitForExistenceWithTimeout:5]);
    [second tap];
    XCUIElement *open = [self.app.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label IN %@", @[@"Open", @"열기"]]].firstMatch;
    if ([open waitForExistenceWithTimeout:2]) [open tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        id files = candidate[@"values"][@"file-input"];
        return [files isKindOfClass:NSArray.class] && [files count] == 2;
    }];
    XCTAssertEqual([state[@"values"][@"file-input"] count], 2U);
    XCTAssertTrue([state[@"values"][@"file-input"][0] hasSuffix:@".txt"]);
    XCTAssertEqualObjects(state[@"selected_file_exists"], @YES);
}

- (void)testCameraUnavailableReturnsErrorWithoutChangingFiles {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_PROPS": @"{\"type\":\"file\",\"capture\":\"environment\",\"accept\":\"image/*\",\"label\":\"Camera\"}" }];
    BOOL cameraAvailable = [[self state][@"camera_available"] boolValue];
    [self.app.buttons[@"Camera"] tap];
    if (cameraAvailable) {
        XCUIElement *cancel = [self.app.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label IN %@", @[@"Cancel", @"취소", @"Dismiss"]]].firstMatch;
        XCTAssertTrue([cancel waitForExistenceWithTimeout:8]);
        [cancel tap];
        NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:5];
        while (cancel.exists && deadline.timeIntervalSinceNow > 0) {
            [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.05]];
        }
        XCTAssertFalse(cancel.exists);
        XCTAssertEqualObjects([self state][@"values"][@"settings-input"], @[]);
        return;
    }
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"error"] isKindOfClass:NSString.class]; }];
    XCTAssertTrue([state[@"error"] isKindOfClass:NSString.class]);
    XCTAssertTrue([state[@"error"] containsString:@"camera is unavailable"]);
    XCTAssertEqualObjects(state[@"values"][@"settings-input"], @[]);
}

- (void)testCameraCaptureReturnsSandboxImage {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_PROPS": @"{\"type\":\"file\",\"capture\":\"environment\",\"accept\":\"image/*\",\"label\":\"Camera\"}" }];
    if (![[self state][@"camera_available"] boolValue]) { XCTSkip(@"This simulator has no camera source."); }
    [self.app.buttons[@"Camera"] tap];
    XCUIElement *shutter = self.app.buttons[@"PhotoCapture"];
    XCTAssertTrue([shutter waitForExistenceWithTimeout:8]);
    [shutter tap];
    XCUIElement *usePhoto = [self.app.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label IN %@", @[@"Use Photo", @"사진 사용"]]].firstMatch;
    if (![usePhoto waitForExistenceWithTimeout:8]) {
#if TARGET_OS_SIMULATOR
        XCTSkip(@"The iOS simulator exposes camera UI but does not produce a captured frame. Verify capture completion on hardware.");
#else
        XCTFail(@"Camera capture did not produce a photo for confirmation.");
        return;
#endif
    }
    [usePhoto tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        id files = candidate[@"values"][@"settings-input"];
        return [files isKindOfClass:NSArray.class] && [files count] == 1;
    }];
    NSArray *files = state[@"values"][@"settings-input"];
    XCTAssertEqual(files.count, 1U);
    XCTAssertTrue([files.firstObject hasSuffix:@".jpg"] || [files.firstObject hasSuffix:@".png"]);
    XCTAssertEqualObjects(state[@"selected_file_exists"], @YES);
}

- (void)testPhotoSelectionReturnsSandboxFile {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_PROPS": @"{\"type\":\"file\",\"capture\":\"library\",\"accept\":\"image/*\",\"label\":\"Photos\"}" }];
    [self.app.buttons[@"Photos"] tap];
    // Public landscape photo bundled in a new simulator library.
    XCUIElement *asset = [[self.app.images matchingIdentifier:@"PXGGridLayout-Info"] matchingPredicate:[NSPredicate predicateWithFormat:@"label CONTAINS %@", @"2018"]].firstMatch;
    XCTAssertTrue([asset waitForExistenceWithTimeout:8]);
    CGRect assetFrame = asset.frame;
    [[[self.app coordinateWithNormalizedOffset:CGVectorMake(0,0)] coordinateWithOffset:CGVectorMake(CGRectGetMidX(assetFrame),CGRectGetMidY(assetFrame))] tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        id files = candidate[@"values"][@"settings-input"];
        return [files isKindOfClass:NSArray.class] && [files count] == 1;
    }];
    XCTAssertEqual([state[@"values"][@"settings-input"] count], 1U);
    XCTAssertEqualObjects(state[@"selected_file_exists"], @YES);
}

- (void)testPhotoPickerCancellationPreservesFiles {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_PROPS": @"{\"type\":\"file\",\"capture\":\"library\",\"accept\":\"image/*\",\"label\":\"Photos\"}" }];
    [self.app.buttons[@"Photos"] tap];
    XCUIElement *cancel = [self.app.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label IN %@", @[@"Cancel", @"취소"]]].firstMatch;
    XCTAssertTrue([cancel waitForExistenceWithTimeout:8]);
    [cancel tap];
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:4];
    while (cancel.exists && deadline.timeIntervalSinceNow > 0) { [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.05]]; }
    XCTAssertFalse(cancel.exists);
    XCTAssertEqualObjects([self state][@"values"][@"settings-input"], @[]);
}

- (void)testReadonlyAndDisabledKeepTheirOwnValues {
    NSDictionary *before = [self state][@"values"];
    id readonly = before[@"readonly"];
    id disabled = before[@"disabled"];
    [self tapNode:@"readonly"];
    [self tapNode:@"disabled"];
    NSDictionary *after = [self state];
    XCTAssertEqualObjects(after[@"values"][@"readonly"], readonly);
    XCTAssertEqualObjects(after[@"values"][@"disabled"], disabled);
}

- (void)testCheckboxAndSelectReportExactValues {
    [self tapNode:@"checkbox"];
    NSDictionary *checked = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"values"][@"checkbox"] boolValue];
    }];
    XCTAssertEqualObjects(checked[@"values"][@"checkbox"], @YES);

    [self tapNode:@"select"];
    [self tapBlueOption];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"values"][@"select"] isEqual:@"blue"];
    }];
    XCTAssertEqualObjects(selected[@"values"][@"select"], @"blue");
}

- (void)testFormActionFailureAndReloadReportStructuredState {
    [self tapNode:@"save"];
    NSDictionary *saved = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[self lastActionOrNilInState:state][@"action"] isEqual:@"save"] && state[@"bounds"][@"saved"] != nil;
    }];
    NSDictionary *save = [self lastActionInState:saved];
    XCTAssertEqualObjects(save[@"nodeId"], @"form");
    XCTAssertEqualObjects(save[@"event"], @"submit");
    XCTAssertEqualObjects(save[@"action"], @"save");
    XCTAssertEqualObjects(save[@"target"], @"main-region");
    XCTAssertEqualObjects(save[@"fields"], (@{
        @"displayName": @[@"Ada"], @"secret": @[@"test-secret"], @"readonly": @[@"locked"],
        @"color": @[@"red"], @"tag": @[@"a", @"b"], @"intent": @[@"save"],
    }));
    XCTAssertNotNil(saved[@"bounds"][@"saved"]);

    [self tapNode:@"fail"];
    NSDictionary *failed = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[self lastActionOrNilInState:state][@"action"] isEqual:@"fail"] && [state[@"error"] isEqual:@"Test action failed"];
    }];
    XCTAssertEqualObjects(failed[@"error"], @"Test action failed");

    [self tapNode:@"reload"];
    NSDictionary *reloaded = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[self lastActionOrNilInState:state][@"action"] isEqual:@"reload"] && state[@"bounds"][@"saved"] == nil;
    }];
    XCTAssertNil(reloaded[@"bounds"][@"saved"]);
}

- (void)testOrientationAndHomeResumePreserveState {
    NSDictionary *before = [self state];
    @try {
        XCUIDevice.sharedDevice.orientation = UIDeviceOrientationLandscapeRight;
        NSDictionary *landscapeRight = [self stateAfter:^BOOL(NSDictionary *state) {
            NSDictionary *geometry = state[@"ios_geometry"];
            NSInteger interface = [geometry[@"interface_orientation"] integerValue];
            return [geometry[@"device_orientation"] integerValue] == UIDeviceOrientationLandscapeRight
                && (interface == UIInterfaceOrientationLandscapeLeft || interface == UIInterfaceOrientationLandscapeRight)
                && [state[@"viewport"][@"width"] doubleValue] > [state[@"viewport"][@"height"] doubleValue]
                && [geometry[@"effective_width"] doubleValue] > [geometry[@"effective_height"] doubleValue];
        }];
        XCTAssertEqualObjects(landscapeRight[@"ios_geometry"][@"requested_orientation"], NSNull.null);
        XCTAssertEqual([landscapeRight[@"ios_geometry"][@"device_orientation"] integerValue], UIDeviceOrientationLandscapeRight);
        NSInteger rightInterface = [landscapeRight[@"ios_geometry"][@"interface_orientation"] integerValue];
        XCTAssertTrue(rightInterface == UIInterfaceOrientationLandscapeLeft || rightInterface == UIInterfaceOrientationLandscapeRight);
        XCTAssertGreaterThan([landscapeRight[@"viewport"][@"width"] doubleValue], [landscapeRight[@"viewport"][@"height"] doubleValue]);
        XCTAssertGreaterThan([landscapeRight[@"ios_geometry"][@"effective_width"] doubleValue], [landscapeRight[@"ios_geometry"][@"effective_height"] doubleValue]);

        XCUIDevice.sharedDevice.orientation = UIDeviceOrientationPortrait;
        NSDictionary *portrait = [self stateAfter:^BOOL(NSDictionary *state) {
            NSDictionary *geometry = state[@"ios_geometry"];
            return [geometry[@"device_orientation"] integerValue] == UIDeviceOrientationPortrait
                && [geometry[@"interface_orientation"] integerValue] == UIInterfaceOrientationPortrait
                && [state[@"viewport"][@"height"] doubleValue] > [state[@"viewport"][@"width"] doubleValue]
                && [geometry[@"effective_height"] doubleValue] > [geometry[@"effective_width"] doubleValue];
        }];
        XCTAssertEqualObjects(portrait[@"ios_geometry"][@"requested_orientation"], NSNull.null);
        XCTAssertEqual([portrait[@"ios_geometry"][@"device_orientation"] integerValue], UIDeviceOrientationPortrait);
        XCTAssertEqual([portrait[@"ios_geometry"][@"interface_orientation"] integerValue], UIInterfaceOrientationPortrait);
        XCTAssertGreaterThan([portrait[@"viewport"][@"height"] doubleValue], [portrait[@"viewport"][@"width"] doubleValue]);
        XCTAssertGreaterThan([portrait[@"ios_geometry"][@"effective_height"] doubleValue], [portrait[@"ios_geometry"][@"effective_width"] doubleValue]);
        XCUIDevice.sharedDevice.orientation = UIDeviceOrientationLandscapeLeft;
        NSDictionary *landscape = [self stateAfter:^BOOL(NSDictionary *state) {
            NSInteger interface = [state[@"ios_geometry"][@"interface_orientation"] integerValue];
            return [state[@"ios_geometry"][@"device_orientation"] integerValue] == UIDeviceOrientationLandscapeLeft
                && (interface == UIInterfaceOrientationLandscapeLeft || interface == UIInterfaceOrientationLandscapeRight)
                && [state[@"viewport"][@"width"] doubleValue] > [state[@"viewport"][@"height"] doubleValue];
        }];
        XCTAssertEqualObjects(landscape[@"ios_geometry"][@"requested_orientation"], NSNull.null);
        XCTAssertEqual([landscape[@"ios_geometry"][@"device_orientation"] integerValue], UIDeviceOrientationLandscapeLeft);
        XCTAssertGreaterThan([landscape[@"viewport"][@"width"] doubleValue], [landscape[@"viewport"][@"height"] doubleValue]);
        [[XCUIDevice sharedDevice] pressButton:XCUIDeviceButtonHome];
        [self.app activate];
        NSDictionary *resumed = [self stateAfter:^BOOL(NSDictionary *state) {
            return [state[@"lifecycle"] isEqual:@"resumed"]
                && [state[@"viewport"][@"width"] doubleValue] > [state[@"viewport"][@"height"] doubleValue];
        }];
        XCTAssertEqualObjects(resumed[@"values"], before[@"values"]);
        XCTAssertGreaterThan([resumed[@"viewport"][@"width"] doubleValue], [resumed[@"viewport"][@"height"] doubleValue]);
    } @finally {
        XCUIDevice.sharedDevice.orientation = UIDeviceOrientationPortrait;
    }
}

- (void)testNativeKeyboardAndAssistanceSettings {
    NSArray<NSDictionary *> *cases = @[
        @{ @"props": @{ @"type": @"email" }, @"keyboard": @7, @"secure": @NO },
        @{ @"props": @{ @"type": @"tel" }, @"keyboard": @5, @"secure": @NO },
        @{ @"props": @{ @"type": @"number" }, @"keyboard": @4, @"secure": @NO },
        @{ @"props": @{ @"type": @"url" }, @"keyboard": @3, @"secure": @NO },
        @{ @"props": @{ @"inputMode": @"decimal" }, @"keyboard": @8, @"secure": @NO },
        @{ @"props": @{ @"type": @"password" }, @"keyboard": @0, @"secure": @YES },
        @{ @"props": @{ @"type": @"email", @"inputMode": @"tel" }, @"keyboard": @5, @"secure": @NO },
        @{ @"props": @{}, @"type": @"forms/EmailInput", @"keyboard": @7, @"secure": @NO, @"content_type": @"emailAddress" },
        @{ @"props": @{}, @"type": @"forms/PasswordInput", @"keyboard": @0, @"secure": @YES, @"content_type": @"password" },
        @{ @"props": @{ @"autocorrect": @"on", @"autocapitalize": @"words", @"spellcheck": @YES, @"enterKeyHint": @"done" }, @"keyboard": @0, @"secure": @NO, @"autocorrect": @2, @"autocapitalize": @1, @"spellcheck": @2, @"return_key": @9 },
        @{ @"props": @{ @"autocapitalize": @"sentences", @"enterKeyHint": @"go" }, @"keyboard": @0, @"secure": @NO, @"autocapitalize": @2, @"return_key": @1 },
        @{ @"props": @{ @"autocapitalize": @"characters", @"enterKeyHint": @"next" }, @"keyboard": @0, @"secure": @NO, @"autocapitalize": @3, @"return_key": @4 },
        @{ @"props": @{ @"enterKeyHint": @"search" }, @"keyboard": @0, @"secure": @NO, @"return_key": @6 },
        @{ @"props": @{ @"enterKeyHint": @"send" }, @"keyboard": @0, @"secure": @NO, @"return_key": @7 },
    ];
    for (NSDictionary *testCase in cases) {
        NSData *data = [NSJSONSerialization dataWithJSONObject:testCase[@"props"] options:0 error:nil];
        NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
        NSMutableDictionary *environment = [@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_PROPS": props } mutableCopy];
        if (testCase[@"type"]) {
            environment[@"SDUI_INPUT_TYPE"] = testCase[@"type"];
        }
        [self launchWithEnvironment:environment];
        [self tapNode:@"settings-input"];
        NSDictionary *input = [self state][@"ios_input"];
        XCTAttachment *attachment = [XCTAttachment attachmentWithString:[NSString stringWithFormat:@"case=%@ actual=%@", testCase, input]];
        attachment.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:attachment];
        XCTAssertEqualObjects(input[@"secure"], testCase[@"secure"]);
        XCTAssertEqualObjects(input[@"keyboard_type"], testCase[@"keyboard"]);
        XCTAssertEqualObjects(input[@"autocorrect"], testCase[@"autocorrect"] ?: @1);
        XCTAssertEqualObjects(input[@"autocapitalize"], testCase[@"autocapitalize"] ?: @0);
        XCTAssertEqualObjects(input[@"spellcheck"], testCase[@"spellcheck"] ?: @1);
        XCTAssertEqualObjects(input[@"return_key"], testCase[@"return_key"] ?: @0);
        if (testCase[@"content_type"]) XCTAssertEqualObjects(input[@"content_type"], testCase[@"content_type"]);
    }
}

- (void)testNativeInputModeNoneAndAutocompleteContentTypes {
    NSArray<NSDictionary *> *contentCases = @[
        @{ @"autocomplete": @"username", @"content_type": @"username" },
        @{ @"autocomplete": @"new-password", @"content_type": @"newPassword" },
        @{ @"autocomplete": @"one-time-code", @"content_type": @"oneTimeCode" },
        @{ @"autocomplete": @"off", @"type": @"password", @"content_type": @"" },
    ];
    for (NSDictionary *testCase in contentCases) {
        NSMutableDictionary *properties = [@{ @"autocomplete": testCase[@"autocomplete"] } mutableCopy];
        if (testCase[@"type"]) properties[@"type"] = testCase[@"type"];
        NSData *data = [NSJSONSerialization dataWithJSONObject:properties options:0 error:nil];
        NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
        [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_PROPS": props }];
        [self tapNode:@"settings-input"];
        NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
            return [candidate[@"ios_input"][@"content_type"] isEqual:testCase[@"content_type"]];
        }];
        XCTAssertEqualObjects(state[@"ios_input"][@"content_type"], testCase[@"content_type"]);
    }

    NSData *data = [NSJSONSerialization dataWithJSONObject:@{ @"inputMode": @"none" } options:0 error:nil];
    NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_PROPS": props }];
    [self tapNode:@"settings-input"];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"keyboard_visible"] isEqual:@NO];
    }];
    XCTAssertEqualObjects(state[@"keyboard_visible"], @NO);
    XCTAssertEqualObjects(state[@"focused_input"], @"settings-input");
    XCTAssertEqualObjects(state[@"ios_input"][@"suppressed_keyboard"], @YES);
    XCTAssertGreaterThan([state[@"ios_input"] count], 0U);
}

- (void)testInputModeNoneKeepsEditableProxyContextDuringSelection {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"forms/Input",
        @"SDUI_INPUT_PROPS": @"{\"inputMode\":\"none\",\"label\":\"Editable without keyboard\",\"value\":\"Caller editable text\"}"
    }];
    XCUIElement *field = [self textEntryWithLabel:@"Editable without keyboard"];
    XCTAssertTrue([field waitForExistenceWithTimeout:5]);
    [field tap];
    NSDictionary *focused = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"][@"suppressed_keyboard"] boolValue];
    }];
    XCTAssertTrue([focused[@"ios_input"][@"suppressed_keyboard"] boolValue]);
    XCTAssertTrue([focused[@"ios_input"][@"editable"] boolValue]);
    [[[field coordinateWithNormalizedOffset:CGVectorMake(0, 0)] coordinateWithOffset:CGVectorMake(12., 10.)] doubleTap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"][@"selected_range"][@"length"] integerValue] == 6;
    }];
    XCTAssertEqual([selected[@"ios_input"][@"selected_range"][@"length"] integerValue], 6);
    XCTAssertEqual([selected[@"ios_input"][@"selected_range"][@"location"] integerValue], 0);
    XCTAssertEqual([selected[@"ios_input"][@"text_utf16"] integerValue], 20,
                   @"Keyboard suppression must not replace an editable proxy document with its selected slice.");
    XCTAssertEqualObjects(selected[@"ios_input"][@"text"], @"Caller editable text");
    XCTAssertEqualObjects(selected[@"values"][@"settings-input"], @"Caller editable text");
}

- (void)testNativeWordSelectionAfterKeyboardEditPreservesTheWholeDocument {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"forms/Input",
        @"SDUI_INPUT_PROPS": @"{\"label\":\"Caller editable document\",\"value\":\"Caller seed text\"}"
    }];
    XCUIElement *field = [self textEntryWithLabel:@"Caller editable document"];
    XCTAssertTrue([field waitForExistenceWithTimeout:5]);
    [field tap];
    [self tapVisibleKey:@"x"];
    NSDictionary *edited = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"values"][@"settings-input"] isEqual:@"Caller seed textx"];
    }];
    [self addAttachment:({
        XCTAttachment *attachment = [XCTAttachment attachmentWithString:edited.description];
        attachment.name = @"editable-document-after-keyboard-input";
        attachment.lifetime = XCTAttachmentLifetimeKeepAlways;
        attachment;
    })];
    XCTAssertEqualObjects(edited[@"values"][@"settings-input"], @"Caller seed textx");
    [[[field coordinateWithNormalizedOffset:CGVectorMake(0, 0)]
        coordinateWithOffset:CGVectorMake(32., 20.)] doubleTap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"][@"selected_range"][@"length"] integerValue] == 6;
    }];
    XCTAttachment *attachment = [XCTAttachment attachmentWithString:selected.description];
    attachment.name = @"editable-document-after-word-selection";
    attachment.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:attachment];
    XCTAssertEqual([selected[@"ios_input"][@"selected_range"][@"location"] integerValue], 0);
    XCTAssertEqual([selected[@"ios_input"][@"selected_range"][@"length"] integerValue], 6);
    XCTAssertEqualObjects(selected[@"ios_input"][@"text"], @"Caller seed textx");
    XCTAssertEqualObjects(selected[@"values"][@"settings-input"], @"Caller seed textx");
    [self tapVisibleKey:@"z"];
    NSDictionary *replaced = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"values"][@"settings-input"] isEqual:@"z seed textx"];
    }];
    XCTAssertEqualObjects(replaced[@"values"][@"settings-input"], @"z seed textx");
    // IME edits may use a bounded native context. A later pointer selection
    // must recover its document range and preserve both surrounding fragments.
    [[[field coordinateWithNormalizedOffset:CGVectorMake(0, 0)]
        coordinateWithOffset:CGVectorMake(32., 20.)] doubleTap];
    NSDictionary *selectedAgain = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"][@"selected_range"][@"length"] integerValue] == 4;
    }];
    XCTAssertEqual([selectedAgain[@"ios_input"][@"selected_range"][@"location"] integerValue], 2);
    XCTAssertEqual([selectedAgain[@"ios_input"][@"selected_range"][@"length"] integerValue], 4);
    XCTAssertEqualObjects(selectedAgain[@"ios_input"][@"text"], @"z seed textx");
    [self tapVisibleKey:@"w"];
    NSDictionary *editedAgain = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"values"][@"settings-input"] isEqual:@"z w textx"];
    }];
    XCTAssertEqualObjects(editedAgain[@"values"][@"settings-input"], @"z w textx");
}

- (void)testNativeLoginPasswordPropagatesSecureEntryAndClearsItForEmail {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"account/LoginForm",
        @"SDUI_INPUT_PROPS": @"{}"
    }];
    XCUIElement *password = [self textEntryWithLabel:@"Password"];
    XCTAssertTrue([password waitForExistenceWithTimeout:5]);
    [password tap];
    NSDictionary *secure = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"][@"secure"] boolValue];
    }];
    XCTAssertTrue([secure[@"ios_input"][@"secure"] boolValue],
                  @"The native LoginForm password owns secure entry even without caller keyboard configuration.");
    XCTAssertEqualObjects(secure[@"ios_input"][@"text"], @"");

    XCUIElement *email = [self textEntryWithLabel:@"name@example.com"];
    XCTAssertTrue([email waitForExistenceWithTimeout:3]);
    [email tap];
    NSDictionary *plain = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"][@"proxy_first_responder"] boolValue]
            && [candidate[@"ios_input"][@"secure"] isEqual:@NO];
    }];
    XCTAssertTrue([plain[@"ios_input"][@"proxy_first_responder"] boolValue]);
    XCTAssertEqualObjects(plain[@"ios_input"][@"secure"], @NO);
}

- (void)testGenericRadioStaysSelectedWhenTappedAgain {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_PROPS": @"{\"type\":\"radio\",\"checked\":true,\"label\":\"Radio choice\"}" }];
    [self tapNode:@"settings-input"];
    XCTAssertEqualObjects([self state][@"values"][@"settings-input"], @YES);
}

- (void)testAutofocusPublishesTraitsWithoutTap {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_PROPS": @"{\"autofocus\":true}",
    }];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"] count] > 0;
    }];
    [self assertDefaultTraits:state[@"ios_input"] secure:NO];
    XCTAssertNotNil(state[@"keyboard_visible"]);
}

- (void)testKeyboardKeepsBottomInputVisible {
    [self tapNode:@"tag-b"];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        if (![candidate[@"keyboard"] isKindOfClass:NSDictionary.class]) return NO;
        NSDictionary *field = candidate[@"bounds"][@"tag-b"];
        return [field[@"y"] doubleValue] + [field[@"height"] doubleValue] <= [candidate[@"keyboard"][@"y"] doubleValue] - 11.0;
    }];
    XCTAssertTrue([state[@"keyboard"] isKindOfClass:NSDictionary.class]);
    NSDictionary *field = state[@"bounds"][@"tag-b"];
    XCTAssertLessThanOrEqual([field[@"y"] doubleValue] + [field[@"height"] doubleValue], [state[@"keyboard"][@"y"] doubleValue] - 11.0);
    XCTAssertGreaterThanOrEqual([field[@"y"] doubleValue], [state[@"safe_area"][@"top"] doubleValue]);
    [self tapVisibleKey:@"z"];
    state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"values"][@"tag-b"] isEqual:@"bz"]; }];
    XCTAssertEqualObjects(state[@"values"][@"tag-b"], @"bz");
}

- (void)testNativeProfileRendererSendsEditedSwitch {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"profile" }];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"scene_rendered"] boolValue]; }];
    XCTAssertEqualObjects(state[@"scene_state"][@"drafts"][@"displayName"], @"Ada");
    XCUIElement *toggle = self.app.switches[@"Enable notifications"];
    for (NSUInteger attempt = 0; attempt < 8 && (!toggle.hittable || !CGRectContainsRect(self.app.frame, toggle.frame)); attempt++) [self.app swipeUp];
    XCTAssertTrue(toggle.exists);
    [toggle tap];
    XCUIElement *save = self.app.buttons[@"Save profile"];
    for (NSUInteger attempt = 0; attempt < 8 && (!save.hittable || !CGRectContainsRect(self.app.frame, save.frame)); attempt++) [self.app swipeUp];
    XCTAssertTrue(CGRectContainsRect(self.app.frame, save.frame));
    [save tap];
    state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        id pending = candidate[@"scene_state"][@"pending"];
        return [pending isKindOfClass:NSDictionary.class] && [pending[@"kind"][@"type"] isEqual:@"save"];
    }];
    XCTAssertTrue([state[@"scene_state"][@"pending"] isKindOfClass:NSDictionary.class]);
    XCTAssertEqualObjects(state[@"scene_state"][@"pending"][@"kind"][@"type"], @"save");
    XCTAssertEqualObjects(state[@"scene_state"][@"pending"][@"kind"][@"request"][@"action"], @"save-profile");
    XCTAssertEqualObjects(state[@"scene_state"][@"pending"][@"body"][@"fields"][@"notifications"], @"true");
    XCTAssertEqualObjects(state[@"scene_state"][@"pending"][@"body"][@"fields"][@"displayName"], @"Ada");
}

- (void)testNativeDashboardRendererPaintsRegisteredTile {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"dashboard" }];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"scene_rendered"] boolValue]; }];
    XCTAssertEqualObjects(state[@"scene_state"][@"kind"], @"dashboard");
    XCTAssertEqual([state[@"scene_state"][@"tiles"] count], 2U);
    XCTAssertEqualObjects(state[@"scene_state"][@"tiles"][0][@"key"], @"summary");
    XCTAssertEqualObjects(state[@"scene_state"][@"tiles"][1][@"key"], @"health");
    XCUIElement *summary = self.app.otherElements[@"Dashboard tile summary"];
    XCUIElement *health = self.app.otherElements[@"Dashboard tile health"];
    XCTAssertTrue([summary waitForExistenceWithTimeout:5]);
    XCTAssertTrue([health waitForExistenceWithTimeout:5]);
    XCUIScreenshot *screenshot = self.app.screenshot;
    for (XCUIElement *tile in @[ summary, health ]) {
        CGRect content = CGRectInset(tile.frame, 12, 12);
        XCTAssertGreaterThan([self darkPixelsInRect:content screenshot:screenshot], 40U,
            @"%@ must paint its title and statistic pixels.", tile.label);
    }
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:screenshot];
    screen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:screen];
}

- (void)testPausedCatalogueReviewKeepsNamedFixtureAndNavigates {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"catalogue-review", @"SDUI_FIXTURE_INDEX": @"2137" }];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"fixture_index"] isEqual:@2137]; }];
    XCTAssertEqualObjects(state[@"fixture_name"], @"typography/Heading");
    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:1]];
    XCTAssertEqualObjects([self state][@"fixture_index"], @2137);
    [self.app.buttons[@"Next fixture"] tap];
    state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"fixture_index"] isEqual:@2138]; }];
    XCTAssertEqualObjects(state[@"fixture_index"], @2138);
    [self.app.buttons[@"Previous fixture"] tap];
    state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"fixture_index"] isEqual:@2137]; }];
    XCTAssertEqualObjects(state[@"fixture_index"], @2137);
}

- (void)testSharedContainerChildrenRenderAndEmitFromNestedButton {
    NSDictionary *props = @{ @"align": @"stretch" };
    NSArray *children = @[
        @{
            @"id": @"container-card", @"type": @"layout/Card",
            @"props": @{ @"title": @"Nested Card", @"caption": @"Children inside the shared container" },
            @"children": @[
                @{ @"id": @"child-text", @"type": @"text", @"props": @{ @"text": @"Child rendered inside Card" } },
                @{ @"id": @"container-target", @"type": @"region" },
                @{
                    @"id": @"child-action", @"type": @"button",
                    @"props": @{ @"label": @"Run container action", @"variant": @"primary" },
                    @"event": @{ @"on": @"click", @"action": @"container-action", @"target": @"container-target" }
                }
            ]
        },
        @{
            @"id": @"props-card", @"type": @"layout/Card",
            @"props": @{
                @"title": @"Prop fallback",
                @"text": @"This card renders prop-driven text without child nodes.",
                @"secondaryText": @"Secondary detail", @"secondaryLabel": @"Later"
            }
        },
        @{
            @"id": @"fieldset-props", @"type": @"layout/Fieldset",
            @"props": @{ @"label": @"Shipping address", @"items": @[@"Street", @"City", @"Postcode"] }
        },
        @{
            @"id": @"well-child", @"type": @"layout/Well",
            @"children": @[
                @{ @"id": @"well-text", @"type": @"text", @"props": @{ @"text": @"Well child content" } }
            ]
        }
    ];
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"catalogue-review",
        @"SDUI_FIXTURE_NAME": @"layout/Stack",
        @"SDUI_FIXTURE_PROPS": [self nativeJSON:props],
        @"SDUI_FIXTURE_CHILDREN": [self nativeJSON:children],
        @"SDUI_REDUCED_MOTION": @"1"
    }];
    NSDictionary *loaded = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *bounds = candidate[@"bounds"];
        return [candidate[@"fixture_name"] isEqual:@"layout/Stack"] &&
            bounds[@"child-text"] && bounds[@"child-action"] &&
            bounds[@"props-card"] && bounds[@"fieldset-props"] &&
            bounds[@"well-child"] && bounds[@"well-text"];
    }];
    XCTAssertEqualObjects(loaded[@"fixture_name"], @"layout/Stack");
    XCTAssertTrue(loaded[@"error"] == nil || [loaded[@"error"] isKindOfClass:NSNull.class]);
    NSDictionary *bounds = loaded[@"bounds"];
    for (NSString *nodeID in @[@"child-text", @"child-action", @"props-card", @"fieldset-props", @"well-child", @"well-text"]) {
        XCTAssertGreaterThan([bounds[nodeID][@"width"] doubleValue], 0, @"%@ must paint with width", nodeID);
        XCTAssertGreaterThan([bounds[nodeID][@"height"] doubleValue], 0, @"%@ must paint with height", nodeID);
    }
    for (NSString *nodeID in @[@"child-text", @"child-action"]) {
        XCTAssertGreaterThanOrEqual([bounds[nodeID][@"y"] doubleValue], [bounds[@"container-card"][@"y"] doubleValue],
            @"%@ must render inside the shared Card", nodeID);
        XCTAssertLessThanOrEqual([bounds[nodeID][@"y"] doubleValue] + [bounds[nodeID][@"height"] doubleValue],
            [bounds[@"container-card"][@"y"] doubleValue] + [bounds[@"container-card"][@"height"] doubleValue],
            @"%@ must stay within the shared Card", nodeID);
    }
    XCTAssertGreaterThan([bounds[@"props-card"][@"height"] doubleValue], 80,
        @"Prop-driven Card text and captions must contribute layout height");
    XCTAssertGreaterThan([bounds[@"fieldset-props"][@"height"] doubleValue], 60,
        @"Fieldset item props must contribute layout height");
    XCTAssertGreaterThan([bounds[@"well-child"][@"height"] doubleValue], 40,
        @"Well child content must contribute layout height");
    XCTAttachment *before = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    before.name = @"shared-container-before-action";
    before.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:before];

    XCUIElement *button = self.app.buttons[@"Run container action"];
    XCTAssertTrue([button waitForExistenceWithTimeout:5]);
    [self revealRootGutterElement:button];
    XCTAssertTrue(button.isHittable);
    [button tap];
    NSDictionary *actionState = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *action in candidate[@"actions"]) {
            if ([action[@"nodeId"] isEqual:@"child-action"] &&
                [action[@"event"] isEqual:@"click"] &&
                [action[@"action"] isEqual:@"container-action"] &&
                [action[@"target"] isEqual:@"container-target"]) return YES;
        }
        return NO;
    }];
    BOOL actionObserved = NO;
    for (NSDictionary *action in actionState[@"actions"]) {
        if ([action[@"nodeId"] isEqual:@"child-action"] &&
            [action[@"event"] isEqual:@"click"] &&
            [action[@"action"] isEqual:@"container-action"] &&
            [action[@"target"] isEqual:@"container-target"]) actionObserved = YES;
    }
    XCTAssertTrue(actionObserved, @"The nested button must emit its exact action and region target");
    BOOL clickObserved = NO;
    for (NSDictionary *event in actionState[@"events"]) {
        if ([event[@"node_id"] isEqual:@"child-action"] &&
            [event[@"event"] isEqual:@"click"] &&
            [event[@"value"] isEqual:@"Run container action"]) clickObserved = YES;
    }
    XCTAssertTrue(clickObserved, @"The nested button must emit its local click event");
    XCTAttachment *after = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    after.name = @"shared-container-after-action";
    after.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:after];
}

- (void)captureFixtureIndices:(NSArray<NSNumber *> *)indices {
    for (NSNumber *index in indices) {
        [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"catalogue-review", @"SDUI_FIXTURE_INDEX": index.stringValue }];
        NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"fixture_index"] isEqual:index]; }];
        XCTAssertEqualObjects(state[@"mode"], @"catalogue-review");
        XCTAssertEqualObjects(state[@"fixture_index"], index);
        XCTAssertTrue([state[@"fixture_name"] isKindOfClass:NSString.class]);
        XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
        screen.name = [NSString stringWithFormat:@"fixture-%@-%@", index, state[@"fixture_name"]];
        screen.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:screen];
    }
}

- (void)testCapturePausedCatalogueVisualSamples {
    [self captureFixtureIndices:@[@82, @110, @237, @238, @468, @469, @481, @504, @856, @858, @1074, @1122, @1090, @1091, @1992, @1993, @2137, @2138, @2163, @2164]];
}

- (void)testCapturePausedChartVisualSamples {
    [self captureFixtureIndices:@[@245, @247, @280, @283, @289, @292, @298, @929]];
}

- (void)testCaptureFixedTypographyAndChart {
    [self captureFixtureIndices:@[@858, @929, @2137, @2138, @2163, @2164]];
}

- (void)testDescriptionListRendersColumnsWithoutTopLevelItems {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"description-columns" }];
    for (NSString *label in @[@"Owner: Ada", @"Status: Ready"]) {
        XCUIElement *row = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", label]].firstMatch;
        XCTAssertTrue([row waitForExistenceWithTimeout:5], @"Missing description row: %@", label);
    }
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = @"description-columns";
    screen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:screen];
}

- (void)testInitialChoicesSubmitRawValuesWithoutEditing {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"choice-submission" }];
    NSDictionary *initial = [self state];
    XCTAssertEqualObjects(initial[@"values"][@"plan"], @"pro");
    XCTAssertEqualObjects(initial[@"values"][@"city"], @"lis");
    [self tapNode:@"save-choices"];
    NSDictionary *submitted = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [[self lastActionOrNilInState:candidate][@"action"] isEqual:@"save"];
    }];
    NSDictionary *fields = [self lastActionInState:submitted][@"fields"];
    XCTAssertEqualObjects(fields[@"plan"], @[@"pro"]);
    XCTAssertEqualObjects(fields[@"city"], @[@"lis"]);
    XCTAssertEqualObjects(fields[@"audiences"], (@[@"members", @"guests"]));
}

- (void)testNativePeriodAliasesExposeTheirActualValues {
    NSArray *cases = @[
        @{ @"type": @"forms/QuarterPicker", @"props": @"{\"value\":\"Q1\",\"year\":\"2026\"}", @"value": @"Q1 2026" },
        @{ @"type": @"forms/YearPicker", @"props": @"{\"value\":\"2026\"}", @"value": @"2026" },
        @{ @"type": @"forms/WeekPicker", @"props": @"{\"value\":\"2026-W42\"}", @"value": @"Week 42, 2026" }
    ];
    for (NSDictionary *testCase in cases) {
        [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": testCase[@"type"], @"SDUI_INPUT_PROPS": testCase[@"props"] }];
        NSPredicate *matches = [NSPredicate predicateWithFormat:@"value == %@", testCase[@"value"]];
        XCUIElement *field = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:matches].firstMatch;
        XCTAssertTrue([field waitForExistenceWithTimeout:5], @"%@ must expose its period value", testCase[@"type"]);
        XCTAssertTrue(field.isHittable);
        XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
        screen.name = testCase[@"type"];
        screen.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:screen];
    }
}

- (void)testNativePercentInputShowsItsConfiguredSuffix {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"forms/PercentInput", @"SDUI_INPUT_PROPS": @"{\"label\":\"Tax\",\"value\":\"8\",\"suffix\":\"%\"}" }];
    XCTAssertTrue([self.app.staticTexts[@"%"] waitForExistenceWithTimeout:5]);
    XCTAssertFalse(self.app.staticTexts[@"USD"].exists);
}

- (void)testNativeEyeDropperDisabledStateKeepsItsColor {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"forms/EyeDropper", @"SDUI_INPUT_PROPS": @"{\"name\":\"accent\",\"value\":\"#123456\",\"actionLabel\":\"Sample accent\",\"disabled\":true}" }];
    XCUIElement *sample = self.app.buttons[@"Sample accent"];
    XCTAssertTrue([sample waitForExistenceWithTimeout:5]);
    XCTAssertFalse(sample.enabled);
    [[sample coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.5)] tap];
    NSDictionary *state = [self state];
    XCTAssertEqualObjects(state[@"values"][@"settings-input"], @"#123456");
    XCTAssertEqual([state[@"events"] count], 0U);
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = @"eyedropper-disabled"; screen.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:screen];
}

- (void)assertDisabledCatalogueType:(NSString *)type props:(NSDictionary *)props labels:(NSArray<NSString *> *)labels {
    NSData *data = [NSJSONSerialization dataWithJSONObject:props options:0 error:nil];
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": type,
        @"SDUI_INPUT_PROPS": [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding]
    }];
    NSDictionary *before = [self state];
    XCTAssertEqualObjects(before[@"error"], [NSNull null], @"%@ must load a valid catalogue fixture: %@", type, before[@"error"]);
    for (NSString *label in labels) {
        XCUIElement *control = [[self.app descendantsMatchingType:XCUIElementTypeAny]
            matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", label]].firstMatch;
        XCTAssertTrue([control waitForExistenceWithTimeout:5], @"Missing disabled %@ control %@", type, label);
        XCTAssertFalse(control.enabled, @"%@ must expose %@ as disabled", type, label);
        [self revealCalendarElement:control];
        NSDictionary *visible = [self state];
        CGFloat top = [visible[@"scroll"][@"top"] doubleValue];
        CGFloat bottom = MIN(top + [visible[@"scroll"][@"height"] doubleValue], [self visibleBottomForState:visible]);
        XCTAssertGreaterThanOrEqual(CGRectGetMinY(control.frame), top - 1.0);
        XCTAssertLessThanOrEqual(CGRectGetMaxY(control.frame), bottom + 1.0);
        [[control coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.5)] tap];
    }
    NSDictionary *after = [self state];
    XCTAssertEqualObjects(after[@"values"], before[@"values"]);
    XCTAssertEqual([after[@"events"] count], 0U);
    XCTAssertFalse([after[@"keyboard_visible"] boolValue]);
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = [type stringByAppendingString:@" disabled"];
    screen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:screen];
}

- (void)testNativeDisabledLoginChildrenAreDisabledAndInert {
    [self assertDisabledCatalogueType:@"account/LoginForm"
        props:@{@"disabled": @YES, @"forgotAction": @"recover", @"otherAction": @"register",
            @"providers": @[@{@"label": @"GitHub", @"value": @"github"}]}
        labels:@[@"name@example.com", @"Password", @"Keep me signed in", @"GitHub", @"Forgot password?", @"Sign up"]];
}

- (void)testNativeDisabledApiRequestCannotSend {
    [self assertDisabledCatalogueType:@"devtools/ApiRequestBuilder"
        props:@{@"disabled": @YES, @"method": @"GET", @"endpoint": @"https://api.example.test/items"}
        labels:@[@"Send", @"Params", @"Headers", @"Body", @"Auth"]];
}

- (void)testNativeDisabledContainerActionsAreDisabledAndInert {
    [self assertDisabledCatalogueType:@"devtools/ContainerList"
        props:@{@"disabled": @YES, @"devtools": @{@"containers": @[
            @{@"key": @"api", @"name": @"API", @"image": @"api:test", @"state": @"running"}]}}
        labels:@[@"Stop", @"Restart"]];
}

- (void)testNativeDisabledCalculatorKeysAreInert {
    [self assertDisabledCatalogueType:@"misc/Calculator" props:@{@"disabled": @YES}
        labels:@[@"1", @"="]];
}

- (void)testNativeDisabledPairInputsCannotEditAddOrRemove {
    for (NSString *type in @[@"forms/KeyValueInput", @"forms/ListInput"]) {
        [self assertDisabledCatalogueType:type props:@{
            @"disabled": @YES, @"items": @[@{@"key": @"first", @"value": @"one"}]}
            labels:@[@"Key", @"Value", @"Remove", @"Add pair"]];
    }
}

- (void)testNativeDisabledCronCannotEditOrChoosePreset {
    [self assertDisabledCatalogueType:@"forms/CronEditor" props:@{
        @"disabled": @YES, @"value": @"0 9 * * 1-5", @"max": @3,
        @"now": @"2026-12-05T00:00:00Z"}
        labels:@[@"Hourly"]];
}

- (void)testNativeDisabledPathCannotOpenPicker {
    [self assertDisabledCatalogueType:@"forms/PathInput" props:@{
        @"disabled": @YES, @"label": @"Caller path", @"value": @"/caller/path"}
        labels:@[@"Browse…"]];
}

- (void)testNativeInactiveFileInputsKeepTheirPickerVisible {
    [self assertDisabledCatalogueType:@"forms/Input" props:@{@"type": @"file", @"disabled": @YES}
        labels:@[@"Choose files", @"Browse…"]];
    [self assertDisabledCatalogueType:@"basic/input" props:@{@"type": @"file", @"readonly": @YES}
        labels:@[@"Choose files", @"Browse…"]];
}

- (void)testNativeDisabledDropZonesCannotOpenPicker {
    for (NSString *type in @[@"basic/file-dropzone", @"forms/DropZone", @"files/DragDropFiles"]) {
        [self assertDisabledCatalogueType:type props:@{@"disabled": @YES}
            labels:@[@"Browse…"]];
    }
}

- (void)testNativeDisabledEditorTabsCannotSelectOrClose {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"navigation/EditorTabs",
        @"SDUI_INPUT_PROPS": @"{\"disabled\":true,\"value\":\"one\",\"addLabel\":\"New source file\",\"items\":[{\"value\":\"one\",\"label\":\"one.rs\",\"closable\":true,\"pinnable\":true,\"content\":\"First source\"},{\"value\":\"two\",\"label\":\"two.rs\",\"closable\":true,\"pinnable\":true,\"content\":\"Second source\"}]}"
    }];
    XCUIElement *(^named)(NSString *) = ^XCUIElement *(NSString *label) {
        return [[self.app descendantsMatchingType:XCUIElementTypeAny]
            matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", label]].firstMatch;
    };
    XCUIElement *picker = named(@"Open tab");
    BOOL compact = [picker waitForExistenceWithTimeout:2];
    XCUIElement *selection = compact ? picker : named(@"two.rs");
    XCTAssertTrue([selection waitForExistenceWithTimeout:5], @"EditorTabs must expose its actual %@ selection route.", compact ? @"compact picker" : @"tab strip");
    XCTAssertFalse(selection.enabled);
    for (NSString *label in @[@"Pin", @"Close", @"New source file"]) {
        XCUIElement *control = named(label);
        XCTAssertTrue([control waitForExistenceWithTimeout:5], @"Disabled EditorTabs must keep %@ visible in its active layout.", label);
        XCTAssertFalse(control.enabled, @"Disabled EditorTabs %@ must be inert.", label);
    }
    NSDictionary *before = [self state];
    for (XCUIElement *control in @[selection, named(@"Pin"), named(@"Close"), named(@"New source file")]) {
        [self revealCalendarElement:control];
        [[control coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.5)] tap];
    }
    NSDictionary *after = [self state];
    XCTAssertEqualObjects(after[@"values"], before[@"values"]);
    XCTAssertEqual([after[@"events"] count], 0U);
    XCTAssertFalse([after[@"keyboard_visible"] boolValue]);
}

- (void)testNativeDisabledTodoAndTaskAliasesKeepTheirCheckboxValues {
    for (NSString *type in @[@"documents/TodoItem", @"documents/Checklist", @"project/TaskItem", @"project/TaskList"]) {
        BOOL todo = [type hasPrefix:@"documents/"];
        NSDictionary *props = todo
            ? @{@"disabled": @YES, @"todos": @[
                @{@"id": @"todo-a", @"text": @"Draft release notes", @"checked": @NO},
                @{@"id": @"todo-b", @"text": @"Review accessibility", @"checked": @YES}]}
            : @{@"disabled": @YES, @"items": @[
                @{@"value": @"task-a", @"title": @"Ship candidate", @"done": @NO, @"priority": @"high"},
                @{@"value": @"task-b", @"title": @"Verify metadata", @"done": @YES, @"priority": @"low"}]};
        NSData *data = [NSJSONSerialization dataWithJSONObject:props options:0 error:nil];
        [self launchWithEnvironment:@{@"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": type,
            @"SDUI_INPUT_PROPS": [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding]}];
        NSDictionary *before = [self state];
        XCTAssertEqualObjects(before[@"error"], [NSNull null], @"%@ must load a valid catalogue fixture: %@", type, before[@"error"]);
        NSLog(@"SDUI_COMPLETION_SWITCHES_V1 %@: %@", type, self.app.debugDescription);
        XCTAssertTrue([self.app.switches.firstMatch waitForExistenceWithTimeout:5], @"%@ must expose its native completion toggles.", type);
        XCTAssertEqual(self.app.switches.count, 2U, @"%@ must expose both actual completion checkboxes.", type);
        NSMutableArray *values = [NSMutableArray array];
        for (NSUInteger index = 0; index < 2; index++) {
            XCUIElement *control = [self.app.switches elementBoundByIndex:index];
            XCTAssertTrue([control waitForExistenceWithTimeout:5]);
            XCTAssertFalse(control.enabled, @"%@ completion checkbox must be disabled.", type);
            [values addObject:control.value ?: [NSNull null]];
            [self revealCalendarElement:control];
            [[control coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.5)] tap];
        }
        NSDictionary *after = [self state];
        XCTAssertEqualObjects(after[@"values"], before[@"values"]);
        XCTAssertEqual([after[@"events"] count], 0U);
        for (NSUInteger index = 0; index < 2; index++) {
            XCTAssertEqualObjects([self.app.switches elementBoundByIndex:index].value ?: [NSNull null], values[index]);
        }
        XCTAssertFalse([after[@"keyboard_visible"] boolValue]);
        XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
        screen.name = [type stringByAppendingString:@" disabled completion controls"];
        screen.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:screen];
    }
}

- (void)testNativeDisabledGenerativeSeedCannotRoll {
    for (NSString *type in @[@"generative/SeedInput", @"generative/ImageGenerationPanel"]) {
        [self assertDisabledCatalogueType:type props:@{@"disabled": @YES, @"seed": @"42",
            @"value": @"A calm architectural courtyard",
            @"aspectRatio": @"3:2", @"style": @"photo",
            @"ratios": @[@{@"value": @"1:1", @"label": @"1:1"}, @{@"value": @"3:2", @"label": @"3:2"}],
            @"options": @[@{@"value": @"photo", @"label": @"Photographic"}]}
            labels:@[@"Enhance", @"Aspect ratio 1:1", @"Photographic", @"Roll a seed", @"Generate"]];
    }
}

- (void)testNativeGenerativeRejectsUndeclaredReadonlySetting {
    [self launchWithEnvironment:@{@"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"generative/ImageGenerationPanel",
        @"SDUI_INPUT_PROPS": @"{\"readonly\":true,\"seed\":\"42\"}"}];
    NSDictionary *state = [self state];
    XCTAssertTrue([state[@"error"] isKindOfClass:NSString.class]);
    XCTAssertTrue([state[@"error"] containsString:@"unknown property 'readonly'"]);
    XCTAssertEqual([state[@"events"] count], 0U);
    XCTAssertEqual([state[@"values"] count], 0U);
}

- (void)testNativeGenerativeRTLControlsMirrorAndPromptHitTestingMatchesText {
    NSString *promptValue = @"RTL caller prompt";
    NSDictionary *props = @{@"rtl": @YES, @"name": @"description", @"value": promptValue,
        @"seed": @"2710", @"style": @"photo", @"aspectRatio": @"3:2",
        @"options": @[@{@"value": @"photo", @"label": @"Photo"}, @{@"value": @"sketch", @"label": @"Sketch"}],
        @"ratios": @[@{@"value": @"3:2", @"label": @"Landscape"}]};
    NSData *data = [NSJSONSerialization dataWithJSONObject:props options:0 error:nil];
    [self launchWithEnvironment:@{@"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"generative/ImageGenerationPanel",
        @"SDUI_INPUT_PROPS": [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding]}];
    XCTAssertEqualObjects([self state][@"error"], [NSNull null]);
    XCUIElement *(^named)(NSString *) = ^XCUIElement *(NSString *label) {
        return [[self.app descendantsMatchingType:XCUIElementTypeAny]
            matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", label]].firstMatch;
    };
    XCUIElement *photo = named(@"Photo");
    XCUIElement *sketch = named(@"Sketch");
    XCTAssertTrue([photo waitForExistenceWithTimeout:5]);
    XCTAssertTrue([sketch waitForExistenceWithTimeout:5]);
    XCTAssertGreaterThan(CGRectGetMidX(photo.frame), CGRectGetMidX(sketch.frame));
    XCUIElement *roll = named(@"Roll a seed");
    [self revealCalendarElement:roll];
    XCUIElement *seed = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@ AND value == %@", @"Random", @"2710"]].firstMatch;
    XCTAssertTrue([seed waitForExistenceWithTimeout:5]);
    XCTAssertTrue(roll.isHittable);
    XCTAssertLessThanOrEqual(CGRectGetMaxX(roll.frame), CGRectGetMinX(seed.frame) + 1.0);
    XCTAttachment *layout = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    layout.name = @"generative-rtl-seed-and-roll";
    layout.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:layout];

    XCUIElement *prompt = named(@"Describe an image");
    [self revealCalendarElement:prompt];
    XCTAssertTrue(prompt.isHittable);
    [[prompt coordinateWithNormalizedOffset:CGVectorMake(0.03, 0.25)] tap];
    NSDictionary *left = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"ios_input"][@"text"] isEqual:promptValue]
            && [state[@"ios_input"][@"selected_range"][@"location"] integerValue] == 0;
    }];
    XCTAssertEqualObjects(left[@"ios_input"][@"text"], promptValue);
    XCTAssertEqual([left[@"ios_input"][@"selected_range"][@"location"] integerValue], 0);
    [[prompt coordinateWithNormalizedOffset:CGVectorMake(0.999, 0.25)] tap];
    NSDictionary *right = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"ios_input"][@"selected_range"][@"location"] unsignedIntegerValue] == promptValue.length;
    }];
    XCTAssertEqual([right[@"ios_input"][@"selected_range"][@"location"] unsignedIntegerValue], promptValue.length);
    XCTAssertEqual([right[@"ios_input"][@"selected_range"][@"length"] integerValue], 0);
    XCTAssertEqual([right[@"events"] count], 0U);
    [[prompt coordinateWithNormalizedOffset:CGVectorMake(0.999, 0.25)] tap];
    XCTAttachment *caret = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    caret.name = @"generative-rtl-prompt-caret-at-end";
    caret.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:caret];

    [self revealCalendarElement:seed];
    [seed tap];
    NSDictionary *seedFocused = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"ios_input"][@"text"] isEqual:@"2710"];
    }];
    XCTAssertEqualObjects(seedFocused[@"ios_input"][@"text"], @"2710");
    XCTAssertEqual([seedFocused[@"ios_input"][@"text_utf16"] integerValue], 4);
    [self revealCalendarElement:prompt];
    [[prompt coordinateWithNormalizedOffset:CGVectorMake(0.999, 0.25)] tap];
    NSDictionary *promptAgain = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"ios_input"][@"text"] isEqual:promptValue];
    }];
    XCTAssertEqualObjects(promptAgain[@"ios_input"][@"text"], promptValue);
    XCTAssertEqual([promptAgain[@"ios_input"][@"selected_range"][@"location"] unsignedIntegerValue], promptValue.length);
    XCTAssertEqual([promptAgain[@"events"] count], 0U);
}

- (void)testNativeEditorTabsSelectPinCloseAndAddUpdateTheVisibleDraft {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"navigation/EditorTabs",
        @"SDUI_INPUT_PROPS": @"{\"value\":\"one\",\"addLabel\":\"New source file\",\"items\":[{\"value\":\"one\",\"label\":\"one.rs\",\"closable\":true,\"pinnable\":true,\"content\":\"First source\"},{\"value\":\"two\",\"label\":\"two.rs\",\"closable\":true,\"pinnable\":true,\"content\":\"Second source\"}]}"
    }];
    XCUIElement *(^named)(NSString *) = ^XCUIElement *(NSString *label) {
        return [[self.app descendantsMatchingType:XCUIElementTypeAny]
            matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", label]].firstMatch;
    };
    XCUIElement *picker = named(@"Open tab");
    BOOL compact = [picker waitForExistenceWithTimeout:2];
    XCUIElement *(^currentTabAction)(NSString *) = ^XCUIElement *(NSString *label) {
        if (compact) return named(label);
        XCUIElement *tab = named(@"two.rs");
        XCTAssertTrue([tab waitForExistenceWithTimeout:5], @"The wide tab strip must retain two.rs for %@.", label);
        XCTAssertTrue(tab.isHittable, @"The wide two.rs primary Tab must be hittable before %@.", label);
        XCUIElement *group = [[self.app.otherElements
            matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"two.rs controls"]]
            elementBoundByIndex:0];
        XCTAssertTrue([group waitForExistenceWithTimeout:5], @"The wide two.rs action group must expose %@.", label);
        XCTAssertEqualObjects(group.label, @"two.rs controls", @"Tab actions must be queried through their Group, independently of the primary Tab.");
        NSLog(@"EditorTabs action group for %@: %@", label, group.debugDescription);
        XCUIElement *action = [[[group descendantsMatchingType:XCUIElementTypeButton]
            matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", label]] elementBoundByIndex:0];
        XCTAssertTrue([action waitForExistenceWithTimeout:5], @"The selected wide tab must expose %@ as its child action.", label);
        [self revealCalendarElement:action];
        XCTAssertTrue(action.isHittable, @"The selected wide-tab %@ action must be hittable.", label);
        return action;
    };
    if (compact) {
        [self revealCalendarElement:picker];
        XCTAssertEqualObjects(picker.value, @"one.rs");
        [picker tap];
        XCUIElement *option = named(@"two.rs");
        XCTAssertTrue([option waitForExistenceWithTimeout:5], @"The compact tab picker must expose two.rs.");
        [option tap];
    } else {
        XCUIElement *tab = named(@"two.rs");
        XCTAssertTrue([tab waitForExistenceWithTimeout:5], @"The wide tab strip must expose two.rs.");
        XCTAssertTrue(tab.enabled, @"The wide tab-strip selection route must be enabled.");
        [self revealCalendarElement:tab];
        [tab tap];
    }
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[state[@"events"] lastObject][@"value"][@"value"] isEqual:@"two"];
    }];
    XCTAssertEqualObjects([selected[@"events"] lastObject][@"value"], (@{@"name": @"tab", @"value": @"two", @"selected": @YES}));
    XCUIElement *secondContent = named(@"Second source");
    XCTAssertTrue([secondContent waitForExistenceWithTimeout:5], @"Selecting two.rs must reveal its configured content.");
    for (NSUInteger attempt = 0; attempt < 2; attempt++) {
        XCUIElement *pin = currentTabAction(attempt == 0 ? @"Pin" : @"Unpin");
        [self revealCalendarElement:pin];
        XCTAssertTrue(pin.isHittable, @"The selected tab %@ action must be hittable.", attempt == 0 ? @"Pin" : @"Unpin");
        [pin tap];
        NSDictionary *pinned = [self stateAfter:^BOOL(NSDictionary *state) {
            NSArray *events = state[@"events"];
            if (events.count < 2) return NO;
            NSDictionary *change = events[events.count - 2];
            return [change[@"value"][@"value"] isEqual:@"two"]
                && [change[@"value"][@"pinned"] isEqual:@(attempt == 0)];
        }];
        NSArray *events = pinned[@"events"];
        XCTAssertEqualObjects(events[events.count - 2][@"value"], (@{@"name": @"editor-tab", @"value": @"two", @"pinned": @(attempt == 0)}));
        XCTAssertEqualObjects([events lastObject][@"value"], (@{@"action": @"toggle-pin", @"value": @"two"}));
    }
    XCUIElement *close = currentTabAction(@"Close");
    [self revealCalendarElement:close];
    XCTAssertTrue(close.isHittable, @"The selected tab Close action must be hittable.");
    [close tap];
    NSDictionary *closed = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[[state[@"events"] lastObject][@"value"] objectForKey:@"closed"] boolValue];
    }];
    XCTAssertEqualObjects([closed[@"events"] lastObject][@"value"], (@{@"name": @"editor-tab", @"value": @"two", @"closed": @YES}));
    if (compact) {
        XCTAssertEqualObjects(named(@"Open tab").value, @"one.rs");
    } else {
        XCTAssertTrue([named(@"one.rs") waitForExistenceWithTimeout:5], @"Closing two.rs must keep the selected wide tab visible.");
    }
    XCTAssertTrue([named(@"First source") waitForExistenceWithTimeout:5], @"Closing two.rs must reveal one.rs content.");
    XCUIElement *add = named(@"New source file");
    [self revealCalendarElement:add];
    [add tap];
    NSDictionary *added = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[[state[@"events"] lastObject][@"value"] objectForKey:@"added"] boolValue];
    }];
    XCTAssertEqualObjects([added[@"events"] lastObject][@"value"], (@{@"name": @"editor-tab", @"value": @"untitled-2", @"added": @YES}));
    if (compact) {
        XCTAssertEqualObjects(named(@"Open tab").value, @"untitled-2.rs");
    } else {
        XCTAssertTrue([named(@"untitled-2.rs") waitForExistenceWithTimeout:5], @"Adding a draft must expose it in the wide tab strip.");
    }
    XCUIElement *content = named(@"A new unsaved file.");
    [self revealCalendarElement:content];
    XCTAssertTrue(content.exists);
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = @"Editor tabs current added draft"; screen.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:screen];
}

- (void)testNativeWhiteboardNoteToolDrawsAndZoomsFromActualControls {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"canvas/Whiteboard",
        @"SDUI_INPUT_PROPS": @"{\"canvasLabel\":\"Caller canvas\",\"shapes\":[{\"id\":\"caller\",\"label\":\"Caller note\",\"type\":\"note\",\"x\":10,\"y\":10,\"width\":40,\"height\":30}]}"
    }];
    XCUIElement *note = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Note"]].firstMatch;
    [self revealCalendarElement:note];
    XCTAssertTrue([note waitForExistenceWithTimeout:5]);
    [note tap];
    XCUIElement *canvas = self.app.otherElements[@"Caller canvas"];
    [self revealCalendarElement:canvas];
    XCTAssertTrue([canvas waitForExistenceWithTimeout:5]);
    XCUICoordinate *from = [canvas coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.4)];
    XCUICoordinate *to = [canvas coordinateWithNormalizedOffset:CGVectorMake(0.8, 0.7)];
    [from pressForDuration:0.1 thenDragToCoordinate:to];
    NSDictionary *drawn = [self stateAfter:^BOOL(NSDictionary *state) {
        id value = [[state[@"events"] lastObject] objectForKey:@"value"];
        return [value isKindOfClass:NSDictionary.class]
            && [value[@"shapes"] isKindOfClass:NSArray.class] && [value[@"shapes"] count] == 2;
    }];
    NSDictionary *scene = [drawn[@"events"] lastObject][@"value"];
    XCTAssertEqualObjects([drawn[@"events"] lastObject][@"node_id"], @"settings-input");
    XCTAssertEqualObjects([drawn[@"events"] lastObject][@"event"], @"change");
    XCTAssertEqual([scene[@"shapes"] count], 2U);
    XCTAssertEqualObjects(drawn[@"events"][0][@"event"], @"ely:action");
    XCTAssertEqualObjects(drawn[@"events"][0][@"value"][@"action"], @"change-canvas");
    XCTAssertEqualObjects(drawn[@"events"][0][@"value"][@"scene"], scene);
    XCUIElement *zoom = self.app.buttons[@"Zoom in"];
    [self revealCalendarElement:zoom];
    XCTAssertTrue([zoom waitForExistenceWithTimeout:5]);
    [zoom tap];
    XCTAssertTrue([self.app.buttons[@"150%"] waitForExistenceWithTimeout:5]);
}

- (void)testNativeDisabledWhiteboardToolsAndZoomAreInert {
    [self assertDisabledCatalogueType:@"canvas/Whiteboard" props:@{@"disabled": @YES}
        labels:@[@"Select", @"Note", @"Zoom in"]];
}

- (void)testNativeDisabledFileExplorerCannotSelectOrChangeView {
    [self assertDisabledCatalogueType:@"files/FileExplorer" props:@{
        @"disabled": @YES, @"fileView": @"icons", @"path": @"Home",
        @"directoryEntries": @[@{@"name": @"report.md", @"size": @"128 B", @"bytes": @128}]}
        labels:@[@"List", @"report.md"]];
}

- (void)testNativeDisabledTableStructureCannotAddOrRemoveFields {
    [self assertDisabledCatalogueType:@"devtools/TableStructureEditor" props:@{
        @"disabled": @YES, @"devtools": @{@"fields": @[@{@"name": @"id", @"type": @"int", @"primary": @YES}]}}
        labels:@[@"Remove the field", @"Add field"]];
}

- (void)testNativeDisabledDocumentViewerSearchCannotEdit {
    [self assertDisabledCatalogueType:@"devtools/DocumentViewer"
        props:@{@"disabled": @YES, @"json": @"{\"caller\":{\"version\":1}}"}
        labels:@[@"Filter keys..."]];
}

- (void)testNativeDisabledBlameCommitCannotActivate {
    [self assertDisabledCatalogueType:@"git/BlameView"
        props:@{@"disabled": @YES, @"path": @"src/caller.rs", @"rows": @[
            @{@"line": @1, @"text": @"fn caller() {}", @"author": @"Caller",
                @"age": @"recent", @"revision": @"a1b2c3d"}]}
        labels:@[@"Caller, recent, Update"]];
}

- (void)testNativeBlameCommitEmitsTheExactCallerRevision {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"git/BlameView",
        @"SDUI_INPUT_PROPS": @"{\"path\":\"src/caller.rs\",\"rows\":[{\"line\":1,\"text\":\"fn caller() {}\",\"author\":\"Caller\",\"age\":\"recent\",\"revision\":\"a1b2c3d\"}]}"
    }];
    XCUIElement *commit = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Caller, recent, Update"]].firstMatch;
    XCTAssertTrue([commit waitForExistenceWithTimeout:5]);
    XCTAssertTrue(commit.enabled);
    [commit tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"events"] count] == 1; }];
    XCTAssertEqual([state[@"events"] count], 1U);
    XCTAssertEqualObjects(state[@"events"][0][@"event"], @"ely:action");
    XCTAssertEqualObjects(state[@"events"][0][@"value"], @"a1b2c3d");
}

- (void)testNativeBlameLongCodeLinePansHorizontallyWithoutMovingThePageOrEmittingActions {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"git/BlameView",
        @"SDUI_INPUT_PROPS": @"{\"path\":\"src/scroll.rs\",\"rows\":[{\"line\":1,\"text\":\"const long_source = \\\"START_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx_END\\\";\",\"author\":\"Reviewer\",\"age\":\"recent\",\"revision\":\"a1b2c3d\"}]}"
    }];
    NSDictionary *before = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"bounds"][@"settings-input"] isKindOfClass:NSDictionary.class]
            && [state[@"scroll"] isKindOfClass:NSDictionary.class];
    }];
    NSDictionary *scrollBefore = before[@"scroll"];
    NSUInteger eventsBefore = [before[@"events"] count];
    XCUIElement *line = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label CONTAINS %@", @"END"]].firstMatch;
    XCTAssertTrue([line waitForExistenceWithTimeout:5]);
    XCTAssertTrue(line.isHittable, @"The real accessibility row for the long source line must be hittable.");
    XCTAssertTrue([line.label containsString:@"END"], @"The supplied END token must reach the native accessibility row.");
    CGRect lineFrame = line.frame;
    XCTAssertGreaterThan(lineFrame.size.width, 80.);
    XCTAssertGreaterThan(lineFrame.size.height, 20.);

    XCTAttachment *beforeScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    beforeScreen.name = @"native-blame-horizontal-before";
    beforeScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:beforeScreen];

    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    CGFloat dragY = CGRectGetMinY(lineFrame) + lineFrame.size.height * 0.75;
    XCUICoordinate *start = [origin coordinateWithOffset:CGVectorMake(CGRectGetMaxX(lineFrame) - 20., dragY)];
    XCUICoordinate *end = [origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(lineFrame) + 20., dragY)];
    [start pressForDuration:0.1 thenDragToCoordinate:end];

    NSDictionary *after = [self state];
    NSDictionary *scrollAfter = after[@"scroll"];
    XCTAssertEqualWithAccuracy([scrollAfter[@"x"] doubleValue], [scrollBefore[@"x"] doubleValue], 0.5,
                               @"A horizontal Blame-code drag must not move the root page horizontally.");
    XCTAssertEqualWithAccuracy([scrollAfter[@"y"] doubleValue], [scrollBefore[@"y"] doubleValue], 0.5,
                               @"A horizontal Blame-code drag must not move the root page vertically.");
    XCTAssertEqual([after[@"events"] count], eventsBefore,
                   @"Panning source text must not emit an action or change event.");

    for (NSUInteger pass = 0; pass < 12; pass++) {
        [start pressForDuration:0.1 thenDragToCoordinate:end];
    }
    after = [self state];
    XCTAssertEqualWithAccuracy([after[@"scroll"][@"x"] doubleValue], [scrollBefore[@"x"] doubleValue], 0.5);
    XCTAssertEqualWithAccuracy([after[@"scroll"][@"y"] doubleValue], [scrollBefore[@"y"] doubleValue], 0.5);
    XCTAssertEqual([after[@"events"] count], eventsBefore);

    XCTAttachment *afterScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    afterScreen.name = @"native-blame-horizontal-after-thirteen-drags-end-review";
    afterScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:afterScreen];
    XCTAttachment *review = [XCTAttachment attachmentWithString:@"Screenshot review required: the native accessibility row exposes the full source text, including END, before the drag, but neither the validation state nor the accessibility tree exposes the inner horizontal code-scroll offset or a token frame. Compare the KeepAlways before/after screenshots to verify END is visually reachable."];
    review.name = @"native-blame-end-reachability-screenshot-review-required";
    review.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:review];
}

- (void)testNativeBlameLastLineRemainsReachableThroughItsOwnVerticalViewport {
    NSMutableArray *rows = [NSMutableArray array];
    for (NSUInteger line = 1; line <= 20; line++) {
        [rows addObject:@{@"line": @(line), @"text": [NSString stringWithFormat:@"tail-row-%lu", (unsigned long)line],
            @"author": @"Reviewer", @"age": @"recent", @"revision": @"a1b2c3d"}];
    }
    NSData *data = [NSJSONSerialization dataWithJSONObject:@{@"path": @"src/vertical.rs", @"rows": rows} options:0 error:nil];
    [self launchWithEnvironment:@{@"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"git/BlameView",
        @"SDUI_INPUT_PROPS": [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding]}];
    NSDictionary *before = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"bounds"][@"settings-input"] isKindOfClass:NSDictionary.class];
    }];
    NSDictionary *bounds = before[@"bounds"][@"settings-input"];
    CGFloat left = [bounds[@"x"] doubleValue], top = [bounds[@"y"] doubleValue];
    CGFloat width = [bounds[@"width"] doubleValue], height = [bounds[@"height"] doubleValue];
    XCTAssertGreaterThan(height, 80.);
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    XCUICoordinate *start = [origin coordinateWithOffset:CGVectorMake(left + width * 0.7, top + height - 20.)];
    XCUICoordinate *end = [origin coordinateWithOffset:CGVectorMake(left + width * 0.7, top + 20.)];
    XCUIElement *last = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"20 tail-row-20"]].firstMatch;
    for (NSUInteger pass = 0; pass < 16; pass++) {
        if (last.exists && last.isHittable && CGRectGetMinY(last.frame) >= top
            && CGRectGetMaxY(last.frame) <= top + height) break;
        [start pressForDuration:0.1 thenDragToCoordinate:end];
    }
    XCTAssertTrue(last.exists && last.isHittable, @"The final source line must become reachable inside Blame's own list.");
    XCTAssertGreaterThanOrEqual(CGRectGetMinY(last.frame), top);
    XCTAssertLessThanOrEqual(CGRectGetMaxY(last.frame), top + height);
    NSDictionary *after = [self state];
    XCTAssertEqualWithAccuracy([after[@"scroll"][@"y"] doubleValue], [before[@"scroll"][@"y"] doubleValue], 0.5);
    XCTAssertEqual([after[@"events"] count], [before[@"events"] count]);
    XCTAttachment *shot = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    shot.name = @"native-blame-final-line-inside-vertical-viewport";
    shot.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:shot];
}

- (void)testNativeGitChangesActionsEmitTheExactCallerFileAndSection {
    [self launchWithEnvironment:@{@"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"git/ChangesList",
        @"SDUI_INPUT_PROPS": @"{\"stagedChanges\":[{\"path\":\"src/staged.rs\",\"status\":\"modified\"}],\"changes\":[{\"path\":\"src/caller.rs\",\"status\":\"modified\"}]}"}];
    NSArray *actions = @[
        @{@"label": @"Stage", @"value": @{@"path": @"src/caller.rs", @"section": @"Unstaged", @"action": @"Stage"}},
        @{@"label": @"Unstage", @"value": @{@"path": @"src/staged.rs", @"section": @"Staged", @"action": @"Unstage"}},
        @{@"label": @"Discard changes", @"value": @{@"path": @"src/caller.rs", @"section": @"Unstaged", @"action": @"Discard"}},
        @{@"label": @"Stage all", @"value": @{@"stageAll": @YES}},
        @{@"label": @"Unstage all", @"value": @{@"stageAll": @NO}}
    ];
    NSUInteger count = 0;
    for (NSDictionary *action in actions) {
        XCUIElement *button = self.app.buttons[action[@"label"]];
        [self revealCalendarElement:button];
        XCTAssertTrue(button.isHittable);
        [button tap];
        count++;
        NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"events"] count] == count; }];
        XCTAssertEqual([state[@"events"] count], count);
        XCTAssertEqualObjects([state[@"events"] lastObject][@"event"], @"ely:action");
        XCTAssertEqualObjects([state[@"events"] lastObject][@"value"], action[@"value"]);
    }
    XCUIElementQuery *openButtons = [self.app.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Open file"]];
    XCTAssertEqual(openButtons.count, 2U);
    XCUIElement *open = openButtons.firstMatch;
    [self revealCalendarElement:open];
    [open tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"events"] count] == count + 1; }];
    XCTAssertEqual([state[@"events"] count], count + 1);
    XCTAssertEqualObjects([state[@"events"] lastObject][@"value"],
        (@{@"path": @"src/staged.rs", @"section": @"Staged", @"action": @"Open"}));
}

- (void)testNativeDisabledGitChangesActionsAreDisabledAndInert {
    [self assertDisabledCatalogueType:@"git/ChangesList"
        props:@{@"disabled": @YES,
            @"stagedChanges": @[@{@"path": @"src/staged.rs", @"status": @"modified"}],
            @"changes": @[@{@"path": @"src/unstaged.rs", @"status": @"modified"}]}
        labels:@[@"Unstage", @"Discard changes", @"Stage"]];
}

- (void)testNativeDisabledConnectionManagerActionsAreDisabledAndInert {
    [self assertDisabledCatalogueType:@"devtools/ConnectionManager"
        props:@{@"disabled": @YES, @"devtools": @{@"connections": @[
            @{@"key": @"primary", @"name": @"Primary", @"engine": @"postgres",
                @"host": @"db.example.test", @"database": @"app", @"state": @"idle"}]}}
        labels:@[@"Edit", @"Remove", @"New"]];
}

- (void)testNativeConnectionFormSavesAndTestsTheActuallyEditedCallerDraft {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"devtools/ConnectionManager",
        @"SDUI_INPUT_PROPS": @"{\"devtools\":{\"connections\":[{\"key\":\"primary\",\"name\":\"Primary\",\"engine\":\"PostgreSQL\",\"host\":\"db.primary\",\"port\":5432,\"database\":\"catalogue\",\"tls\":true}]}}"
    }];
    XCUIElement *name = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"value == %@", @"Primary"]].firstMatch;
    XCTAssertTrue([name waitForExistenceWithTimeout:5]);
    [self revealCalendarElement:name];
    [name tap];
    [self tapVisibleKey:@"x"];
    NSString *editedName = @"Primaryx";
    XCUIElement *editedField = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"value == %@", editedName]].firstMatch;
    XCTAssertTrue([editedField waitForExistenceWithTimeout:5]);
    XCTAssertEqualObjects(editedField.value, editedName);
    XCUIElement *save = self.app.buttons[@"Save"];
    [self revealCalendarElement:save];
    [save tap];
    NSDictionary *saved = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"events"] count] == 1; }];
    XCTAssertEqual([saved[@"events"] count], 1U);
    NSDictionary *value = saved[@"events"][0][@"value"];
    XCTAssertEqualObjects(saved[@"events"][0][@"event"], @"ely:action");
    XCTAssertEqualObjects(value[@"action"], @"save-connection");
    XCTAssertEqualObjects(value[@"connection"][@"key"], @"primary");
    XCTAssertEqualObjects(value[@"connection"][@"name"], editedName);
    XCTAssertEqualObjects(value[@"connection"][@"host"], @"db.primary");
    XCTAssertEqualObjects(value[@"connection"][@"port"], @5432);
    XCUIElement *test = self.app.buttons[@"Test"];
    [self revealCalendarElement:test];
    [test tap];
    NSDictionary *tested = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"events"] count] == 2; }];
    XCTAssertEqual([tested[@"events"] count], 2U);
    XCTAssertEqualObjects(tested[@"events"][1][@"value"][@"action"], @"test-connection");
    XCTAssertEqualObjects(tested[@"events"][1][@"value"][@"connection"][@"name"], editedName);
}

- (void)testNativeContainerActionsKeepTheirOwnCallerKeys {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"devtools/ContainerList",
        @"SDUI_INPUT_PROPS": @"{\"devtools\":{\"containers\":[{\"key\":\"api\",\"name\":\"API\",\"image\":\"api:test\",\"state\":\"running\"}]}}"
    }];
    XCUIElement *stop = self.app.buttons[@"Stop"];
    XCTAssertTrue([stop waitForExistenceWithTimeout:5]);
    XCTAssertTrue(stop.enabled);
    [stop tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"events"] count] == 1; }];
    XCTAssertEqual([state[@"events"] count], 1U);
    XCTAssertEqualObjects(state[@"events"][0][@"event"], @"ely:action");
    XCTAssertEqualObjects(state[@"events"][0][@"value"][@"toggle"], @"api");
    [self.app.buttons[@"Restart"] tap];
    state = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"events"] count] == 2; }];
    XCTAssertEqual([state[@"events"] count], 2U);
    XCTAssertEqualObjects(state[@"events"][1][@"value"][@"restart"], @"api");
}

- (void)testNativeDisabledThemeDensityCannotChange {
    [self assertDisabledCatalogueType:@"theme/ThemeEditor"
        props:@{@"disabled": @YES}
        labels:@[@"Compact", @"Standard", @"Comfortable"]];
}

- (void)testNativeThemeChangeIncludesTheCurrentCallerDraft {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"theme/ThemeEditor",
        @"SDUI_INPUT_PROPS": @"{\"density\":\"compact\",\"fontScale\":1.25,\"radius\":0.75,\"highContrast\":true,\"reducedMotion\":true,\"colors\":[{\"token\":\"--accent\",\"color\":\"#112233\",\"label\":\"Accent\"}]}"
    }];
    XCUIElement *densityMenu = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@ AND value == %@", @"Density", @"Compact"]].firstMatch;
    if ([densityMenu waitForExistenceWithTimeout:2]) {
        XCTAssertTrue(densityMenu.isHittable);
        [densityMenu tap];
    }
    XCUIElement *comfortable = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Comfortable"]].firstMatch;
    XCTAssertTrue([comfortable waitForExistenceWithTimeout:5]);
    [comfortable tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"events"] count] == 1; }];
    XCTAssertEqual([state[@"events"] count], 1U);
    NSDictionary *event = state[@"events"][0];
    XCTAssertEqualObjects(event[@"event"], @"change");
    NSDictionary *draft = event[@"value"];
    XCTAssertEqualObjects(draft[@"density"], @"comfortable");
    XCTAssertEqualObjects(draft[@"fontScale"], @1.25);
    XCTAssertEqualObjects(draft[@"radiusScale"], @0.75);
    XCTAssertEqualObjects(draft[@"highContrast"], @YES);
    XCTAssertEqualObjects(draft[@"reducedMotion"], @YES);
    XCTAssertEqualObjects(draft[@"colors"][@"accent"], @"#112233");
}

- (void)testNativeRTLThemeEditorUsesLogicalDensityAndMirroredSlider {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"theme/ThemeEditor",
        @"SDUI_INPUT_PROPS": @"{\"rtl\":true,\"density\":\"compact\",\"fontScale\":1.0,\"radius\":0.75,\"highContrast\":false,\"reducedMotion\":false}"
    }];
    NSDictionary *initial = [self state];
    NSString *type = [initial[@"font_scale"] doubleValue] > 3.0 ? @"maximum" : @"normal";
    XCTAttachment *before = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    before.name = [NSString stringWithFormat:@"rtl-theme-editor-%@-before", type];
    before.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:before];

    XCUIElement *picker = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@ AND value == %@", @"Density", @"Compact"]].firstMatch;
    if ([picker waitForExistenceWithTimeout:2]) {
        [self revealCalendarElement:picker];
        XCTAssertTrue(picker.isHittable, @"The compact density picker must remain reachable.");
        [picker tap];
    }
    XCUIElement *comfortable = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Comfortable"]].firstMatch;
    XCTAssertTrue([comfortable waitForExistenceWithTimeout:5]);
    [self revealCalendarElement:comfortable];
    [comfortable tap];
    NSDictionary *densityChanged = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[state[@"events"] lastObject][@"value"][@"density"] isEqual:@"comfortable"];
    }];
    XCTAssertEqualObjects([densityChanged[@"events"] lastObject][@"event"], @"change");
    XCTAssertEqualObjects([densityChanged[@"events"] lastObject][@"value"][@"density"], @"comfortable");

    XCUIElement *corners = self.app.otherElements[@"Corners"];
    XCUIElement *slider = [[corners descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"value == %@", @"0.75"]].firstMatch;
    XCTAssertTrue([slider waitForExistenceWithTimeout:2], @"ThemeEditor must expose its corner slider value.");
    if (!slider.exists) return;
    [self revealCalendarElement:slider];
    XCTAssertTrue(slider.isHittable, @"The corner slider must be tappable.");
    XCTAssertGreaterThan(slider.frame.size.width, 20., @"The corner slider needs a usable horizontal track.");
    if (!slider.isHittable || slider.frame.size.width <= 20.) return;
    CGRect frame = slider.frame;
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    XCUICoordinate *start = [origin coordinateWithOffset:CGVectorMake(CGRectGetMidX(frame), CGRectGetMidY(frame))];
    XCUICoordinate *end = [origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(corners.frame) + 8., CGRectGetMidY(frame))];
    [start pressForDuration:0.1 thenDragToCoordinate:end];
    NSDictionary *sliderChanged = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[state[@"events"] lastObject][@"value"][@"radiusScale"] isEqual:@2];
    }];
    XCTAssertEqualObjects([sliderChanged[@"events"] lastObject][@"value"][@"radiusScale"], @2,
                           @"RTL places the logical maximum at the horizontal left edge.");
    XCTAssertEqualObjects([sliderChanged[@"events"] lastObject][@"value"][@"density"], @"comfortable");

    XCTAttachment *after = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    after.name = [NSString stringWithFormat:@"rtl-theme-editor-%@-after-density-and-slider", type];
    after.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:after];
}

- (void)testNativeThemeApplyAndRestoreUseTheActuallyEditedTokens {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"theme/ThemeEditor",
        @"SDUI_INPUT_PROPS": @"{\"density\":\"compact\",\"radius\":0.75,\"fontScale\":1.25,\"highContrast\":true,\"reducedMotion\":false,\"tokens\":\"--caller-ink: #445566;\",\"action\":\"store-caller-theme\",\"actionLabel\":\"Store theme\",\"restoreAction\":\"restore-caller-theme\"}"
    }];
    XCUIElement *tokens = [self textEntryWithLabel:@"Theme tokens"];
    [self revealCalendarElement:tokens];
    XCTAssertTrue([tokens waitForExistenceWithTimeout:5]);
    [tokens tap];
    [self tapVisibleKey:@"x"];
    NSPredicate *hasEdit = [NSPredicate predicateWithFormat:@"value CONTAINS %@", @"x"];
    [self expectationForPredicate:hasEdit evaluatedWithObject:tokens handler:nil];
    [self waitForExpectationsWithTimeout:5 handler:nil];
    NSString *editedTokens = tokens.value;
    XCTAssertTrue([editedTokens containsString:@"x"]);
    XCUIElement *apply = self.app.buttons[@"Store theme"];
    [self revealCalendarElement:apply];
    [apply tap];
    NSDictionary *applied = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[state[@"events"] lastObject][@"value"] isKindOfClass:NSDictionary.class]
            && [[state[@"events"] lastObject][@"value"][@"action"] isEqual:@"store-caller-theme"];
    }];
    NSDictionary *value = [applied[@"events"] lastObject][@"value"];
    XCTAssertEqualObjects(value[@"action"], @"store-caller-theme");
    XCTAssertEqualObjects(value[@"formData"][@"tokens"], editedTokens);
    XCTAssertEqualObjects(value[@"formData"][@"density"], @"compact");
    XCTAssertEqualObjects(value[@"formData"][@"radius"], @"0.75");
    XCTAssertEqualObjects(value[@"formData"][@"fontScale"], @"1.25");
    XCTAssertEqualObjects(value[@"formData"][@"highContrast"], @"on");
    XCTAssertNil(value[@"formData"][@"reducedMotion"]);
    XCUIElement *restore = self.app.buttons[@"Back to Ely’s theme"];
    [self revealCalendarElement:restore];
    [restore tap];
    NSDictionary *restored = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[state[@"events"] lastObject][@"value"] isKindOfClass:NSDictionary.class]
            && [[state[@"events"] lastObject][@"value"][@"action"] isEqual:@"restore-caller-theme"];
    }];
    XCTAssertEqualObjects([restored[@"events"] lastObject][@"value"][@"action"], @"restore-caller-theme");
    XCTAssertEqualObjects([restored[@"events"] lastObject][@"value"][@"formData"][@"tokens"], editedTokens);
    NSUInteger actions = 0;
    for (NSDictionary *event in restored[@"events"]) if ([event[@"event"] isEqual:@"ely:action"]) actions++;
    XCTAssertEqual(actions, 2U);
}

- (void)testNativeDisabledTwoFactorCodeAndRecoveryAreInert {
    [self assertDisabledCatalogueType:@"account/TwoFactorInput" props:@{@"disabled": @YES}
        labels:@[@"Authentication code", @"Use a recovery code"]];
}

- (void)testNativePinInitialValueAndPartialChangesFromTheRealKeyboard {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"forms/PinInput",
        @"SDUI_INPUT_PROPS": @"{\"label\":\"Caller PIN\",\"items\":[0,1,2,3,4,5,6,7,8,9,10,11],\"value\":\"a1b2\"}"
    }];
    XCUIElement *code = [self textEntryWithLabel:@"Caller PIN"];
    XCTAssertTrue([code waitForExistenceWithTimeout:5]);
    XCTAssertEqualObjects(code.value, @"12");
    [code tap];
    if (!self.app.keys[@"3"].exists) [self tapVisibleKey:@"more"];
    [self tapVisibleKey:@"3"];
    NSDictionary *changed = [self stateAfter:^BOOL(NSDictionary *state) {
        NSDictionary *event = [state[@"events"] lastObject];
        return [event[@"value"] isEqual:@"123"];
    }];
    XCTAssertEqualObjects([changed[@"events"] lastObject][@"value"], @"123");
    for (NSString *digit in @[@"4", @"5", @"6", @"7", @"8", @"9", @"0", @"1", @"2"]) [self tapVisibleKey:digit];
    NSDictionary *completed = [self stateAfter:^BOOL(NSDictionary *state) {
        return [[[state[@"events"] lastObject] objectForKey:@"value"] isEqual:@"123456789012"];
    }];
    XCTAssertEqualObjects([completed[@"events"] lastObject][@"event"], @"change");
    XCTAssertEqualObjects([completed[@"events"] lastObject][@"value"], @"123456789012");
    XCTAssertEqual([completed[@"events"] count], 10U);
    XCTAttachment *visible = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    visible.name = @"Completed twelve-slot PIN with keyboard";
    visible.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:visible];
}

- (void)testNativeTwoFactorCompletesOnceFromTheRealKeyboard {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"account/TwoFactorInput",
        @"SDUI_INPUT_PROPS": @"{}"
    }];
    XCUIElement *code = [self textEntryWithLabel:@"Authentication code"];
    XCTAssertTrue([code waitForExistenceWithTimeout:5]);
    [code tap];
    if (!self.app.keys[@"1"].exists) [self tapVisibleKey:@"more"];
    for (NSString *digit in @[@"1", @"2", @"3", @"4", @"5", @"6"]) [self tapVisibleKey:digit];
    NSDictionary *completed = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"events"] count] == 1; }];
    XCTAssertEqual([completed[@"events"] count], 1U);
    XCTAssertEqualObjects(completed[@"events"][0][@"event"], @"change");
    XCTAssertEqualObjects(completed[@"events"][0][@"value"], @"123456");
    XCUIElement *recovery = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Use a recovery code"]].firstMatch;
    [self revealCalendarElement:recovery];
    [recovery tap];
    NSDictionary *recovered = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"events"] count] == 2; }];
    XCTAssertEqual([recovered[@"events"] count], 2U);
    XCTAssertEqualObjects(recovered[@"events"][1][@"event"], @"ely:action");
    XCTAssertEqualObjects(recovered[@"events"][1][@"value"], @"recovery-code");
}

- (void)testNativeDocumentModePreservesTheCallerText {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"documents/MarkdownEditor",
        @"SDUI_INPUT_PROPS": @"{\"value\":\"Caller document body\",\"markdownMode\":\"visual\"}"
    }];
    XCUIElement *mode = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Document mode"]].firstMatch;
    if ([mode waitForExistenceWithTimeout:3]) {
        XCTAssertTrue(mode.isHittable);
        [mode tap];
    }
    XCUIElement *source = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Source"]].firstMatch;
    XCTAssertTrue([source waitForExistenceWithTimeout:5]);
    [source tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"events"] count] == 1; }];
    XCTAssertEqual([state[@"events"] count], 1U);
    XCTAssertEqualObjects(state[@"events"][0][@"event"], @"ely:change");
    XCTAssertEqualObjects(state[@"events"][0][@"value"][@"name"], @"markdownMode");
    XCTAssertEqualObjects(state[@"events"][0][@"value"][@"value"], @"source");
    XCUIElement *field = [self textEntryWithLabel:@"Write markdown..."];
    XCTAssertTrue([field waitForExistenceWithTimeout:5]);
    XCTAssertEqualObjects(field.value, @"Caller document body");
}

- (void)testNativeDisabledSegmentsAreDisabledAndInert {
    [self assertDisabledCatalogueType:@"buttons/SegmentedControl"
        props:@{@"disabled": @YES, @"value": @"day", @"items": @[
            @{@"label": @"Day", @"value": @"day"}, @{@"label": @"Month", @"value": @"month"}]}
        labels:@[@"Day", @"Month"]];
}

- (void)testNativeDisabledBillingDownloadIsDisabledAndInert {
    [self assertDisabledCatalogueType:@"account/BillingHistory"
        props:@{@"disabled": @YES, @"items": @[@{
            @"value": @"invoice-2026-09", @"label": @"Pro monthly",
            @"description": @"Pro monthly", @"date": @"2026-09-01",
            @"amount": @"20.00", @"status": @"paid"}]}
        labels:@[@"Download"]];
}

- (void)testNativeDisabledSessionActionsAreDisabledAndInert {
    [self assertDisabledCatalogueType:@"account/SessionList"
        props:@{@"disabled": @YES, @"othersAction": @"sign-out-others", @"items": @[
            @{@"value": @"current", @"label": @"This phone", @"current": @YES},
            @{@"value": @"other", @"label": @"Other device"}]}
        labels:@[@"Sign out", @"Sign out of all other devices"]];
}

- (void)testNativeDisabledRawDocumentEditorsDoNotFocusOrOpenKeyboard {
    [self assertDisabledCatalogueType:@"documents/RichTextEditor"
        props:@{@"disabled": @YES, @"content": @"Caller locked document"}
        labels:@[@"Write document...", @"Request host operation"]];
    [self assertDisabledCatalogueType:@"documents/MarkdownEditor"
        props:@{@"disabled": @YES, @"value": @"Caller locked markdown", @"markdownMode": @"source"}
        labels:@[@"Write markdown...", @"Save markdown with host"]];
}

- (void)testNativeMarkdownSaveUsesTheActuallyEditedNamedDocument {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"documents/MarkdownEditor",
        @"SDUI_INPUT_PROPS": @"{\"value\":\"Caller markdown\",\"markdownMode\":\"source\",\"name\":\"article\",\"action\":\"store-markdown\"}"
    }];
    XCUIElement *field = [self textEntryWithLabel:@"Write markdown..."];
    XCTAssertTrue([field waitForExistenceWithTimeout:5]);
    [field tap];
    [self tapVisibleKey:@"x"];
    NSString *edited = field.value;
    XCTAssertTrue([edited isKindOfClass:NSString.class] && [edited containsString:@"x"]);
    XCUIElement *save = self.app.buttons[@"Save markdown with host"];
    [self revealCalendarElement:save];
    [save tap];
    NSDictionary *saved = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isKindOfClass:NSDictionary.class]
                && [event[@"value"][@"action"] isEqual:@"store-markdown"]) return YES;
        }
        return NO;
    }];
    NSUInteger count = 0;
    for (NSDictionary *event in saved[@"events"]) {
        if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isKindOfClass:NSDictionary.class]
            && [event[@"value"][@"action"] isEqual:@"store-markdown"]) {
            count++;
            XCTAssertEqualObjects(event[@"value"][@"formData"][@"article"], edited);
        }
    }
    XCTAssertEqual(count, 1U);
}

- (void)testNativeReadonlyRichDocumentCanSaveItsCurrentContent {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"documents/RichTextEditor",
        @"SDUI_INPUT_PROPS": @"{\"readonly\":true,\"content\":\"Caller readonly document\",\"action\":\"store-readonly\",\"actionLabel\":\"Store readonly document\"}"
    }];
    XCUIElement *save = self.app.buttons[@"Store readonly document"];
    XCTAssertTrue([save waitForExistenceWithTimeout:5]);
    XCTAssertTrue(save.enabled);
    [save tap];
    NSDictionary *saved = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"events"] count] > 0; }];
    XCTAssertEqual([saved[@"events"] count], 1U);
    NSDictionary *event = [saved[@"events"] firstObject];
    XCTAssertEqualObjects(event[@"event"], @"ely:action");
    XCTAssertEqualObjects(event[@"value"][@"action"], @"store-readonly");
    XCTAssertEqualObjects(event[@"value"][@"formData"][@"content"], @"Caller readonly document");
    XCTAssertFalse([saved[@"keyboard_visible"] boolValue]);
}

- (void)testNativeReadonlyRichDocumentStillSelectsWithoutEditingKeyboard {
    [self launchWithEnvironment:@{
        @"SDUI_SELECTION_DIAGNOSTICS": @"1", @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"documents/RichTextEditor",
        @"SDUI_INPUT_PROPS": @"{\"readonly\":true,\"content\":\"Caller readonly document\"}"
    }];
    XCUIElement *field = self.app.otherElements[@"Write document..."];
    XCTAssertTrue([field waitForExistenceWithTimeout:5]);
    XCTAssertTrue(field.enabled, @"Readonly document text must remain selectable.");
    [field tap];
    NSDictionary *focused = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"][@"suppressed_keyboard"] boolValue];
    }];
    XCTAssertTrue([focused[@"ios_input"][@"suppressed_keyboard"] boolValue]);
    XCTAssertFalse([focused[@"ios_input"][@"editable"] boolValue]);
    [[[field coordinateWithNormalizedOffset:CGVectorMake(0, 0)] coordinateWithOffset:CGVectorMake(32., 20.)] doubleTap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"][@"selected_range"][@"length"] integerValue] > 0;
    }];
    XCTAssertEqual([selected[@"ios_input"][@"selected_range"][@"length"] integerValue], 6);
    XCTAssertNotNil([self visibleCopyMenuItem]);
    XCTAssertFalse([self visibleReadonlyMutationMenuItem]);
    XCTAssertEqual([selected[@"events"] count], 0U);
}

- (void)testNativeDisabledPaletteToolsAreDisabledAndInert {
    [self assertDisabledCatalogueType:@"canvas/ToolPalette"
        props:@{@"disabled": @YES, @"tool": @"brush", @"tools": @[
            @{@"label": @"Select", @"value": @"select"}, @{@"label": @"Brush", @"value": @"brush"}]}
        labels:@[@"Select", @"Brush"]];
}

- (void)testNativeEyeDropperCancellationPreservesItsColor {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"forms/EyeDropper", @"SDUI_INPUT_PROPS": @"{\"name\":\"accent\",\"value\":\"#123456\",\"actionLabel\":\"Sample accent\"}" }];
    XCUIElement *sample = self.app.buttons[@"Sample accent"];
    XCTAssertTrue([sample waitForExistenceWithTimeout:5]);
    XCTAssertTrue(sample.enabled);
    [sample tap];
    XCUIElement *close = [self.app.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label IN %@", @[@"Close", @"Done", @"닫기", @"완료"]]].firstMatch;
    BOOL presented = [close waitForExistenceWithTimeout:8];
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = @"eyedropper-native-picker"; screen.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:screen];
    XCTAttachment *tree = [XCTAttachment attachmentWithString:self.app.debugDescription];
    tree.name = @"eyedropper-native-picker-accessibility"; tree.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:tree];
    XCTAssertTrue(presented, @"UIKit color picker must expose its real close control");
    [close tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == 1 && sample.isHittable;
    }];
    XCTAssertTrue(sample.isHittable);
    XCTAssertEqualObjects(state[@"values"][@"settings-input"], @"#123456");
    XCTAssertEqual([state[@"events"] count], 1U);
    XCTAssertEqualObjects(state[@"events"][0][@"event"], @"ely:action");
    XCTAssertEqualObjects(state[@"events"][0][@"value"][@"action"], @"sample-color");
    for (NSDictionary *event in state[@"events"]) XCTAssertNotEqualObjects(event[@"event"], @"change");
    XCTAssertEqualObjects(state[@"error"], NSNull.null);
}

- (void)testNativeEyeDropperReturnsTheActuallySelectedColor {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"forms/EyeDropper", @"SDUI_INPUT_PROPS": @"{\"name\":\"accent\",\"value\":\"#123456\",\"actionLabel\":\"Sample accent\"}" }];
    [self.app.buttons[@"Sample accent"] tap];
    XCTAssertTrue([self.app.otherElements[@"UIColorPickerView"] waitForExistenceWithTimeout:8]);
    XCUIElement *white = [self.app.otherElements matchingPredicate:[NSPredicate predicateWithFormat:@"label IN %@", @[@"흰색 100", @"White 100"]]].firstMatch;
    XCTAssertTrue([white waitForExistenceWithTimeout:5]);
    [[white coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.5)] tap];
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = @"eyedropper-selected-white"; screen.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:screen];
    XCUIElement *close = [self.app.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label IN %@", @[@"Close", @"Done", @"닫기", @"완료"]]].firstMatch;
    [close tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"values"][@"settings-input"] isEqual:@"#ffffff"];
    }];
    XCTAssertEqualObjects(state[@"values"][@"settings-input"], @"#ffffff");
    XCTAssertEqual([state[@"events"] count], 2U);
    NSDictionary *change = [state[@"events"] lastObject];
    XCTAssertEqualObjects(change[@"event"], @"change");
    XCTAssertEqualObjects(change[@"value"], @"#ffffff");
    XCTAssertEqualObjects(state[@"error"], NSNull.null);
}

- (void)testNativeReadonlyAccountInputKeepsSelectionWithoutOpeningAnEditingKeyboard {
    [self launchWithEnvironment:@{ @"SDUI_SELECTION_DIAGNOSTICS": @"1", @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"account/ProfileEditor", @"SDUI_INPUT_PROPS": @"{\"actionLabel\":\"Save readonly profile\",\"fields\":[{\"name\":\"note\",\"label\":\"Readonly caller note\",\"value\":\"Caller readonly note\",\"type\":\"textarea\",\"readonly\":true,\"rows\":2},{\"name\":\"name\",\"label\":\"Editable sibling\",\"value\":\"Ada\"}]}" }];
    XCUIElement *note = self.app.otherElements[@"Readonly caller note"];
    XCTAssertTrue([note waitForExistenceWithTimeout:5]);
    XCTAssertTrue(note.isHittable);
    [note tap];
    NSDictionary *focused = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"ios_input"][@"suppressed_keyboard"] boolValue];
    }];
    XCTAssertEqualObjects(note.value, @"Caller readonly note");
    XCTAssertTrue([focused[@"ios_input"][@"suppressed_keyboard"] boolValue]);
    XCTAssertFalse([focused[@"ios_input"][@"editable"] boolValue]);
    XCTAssertTrue([focused[@"ios_input"][@"selected_range"] isKindOfClass:NSDictionary.class]);
    // Select the visible first-line word; the center of a wide textarea is blank.
    [[[note coordinateWithNormalizedOffset:CGVectorMake(0, 0)] coordinateWithOffset:CGVectorMake(32., 20.)] doubleTap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        id range = candidate[@"ios_input"][@"selected_range"];
        return [range isKindOfClass:NSDictionary.class] && [range[@"length"] integerValue] > 0;
    }];
    XCTAssertEqual([selected[@"ios_input"][@"selected_range"][@"length"] integerValue], 6);
    XCTAssertEqual([focused[@"events"] count], 0U);
    XCUIElement *copy = [self visibleCopyMenuItem];
    XCTAssertNotNil(copy, @"Double-tap word selection must expose the localized public Copy action.");
    XCTAssertFalse([self visibleReadonlyMutationMenuItem], @"Readonly selection must not expose Cut or Paste.");
    [copy tap];
    // The host verifies the payload with simctl pbpaste after this focused test.
    // Reading another app's clipboard here blocks on the runner's paste permission.
    NSLog(@"SDUI_READONLY_COPY_READY");

    XCUICoordinate *start = [[note coordinateWithNormalizedOffset:CGVectorMake(0, 0)] coordinateWithOffset:CGVectorMake(32., 20.)];
    XCUICoordinate *end = [[note coordinateWithNormalizedOffset:CGVectorMake(0, 0)] coordinateWithOffset:CGVectorMake(152., 20.)];
    [start pressForDuration:0.1 thenDragToCoordinate:end];
    XCTAssertEqual([[self state][@"ios_input"][@"selected_range"][@"length"] integerValue], 6,
                   @"A short scrolling gesture must not extend the readonly selection.");
    [start pressForDuration:0.6 thenDragToCoordinate:end];
    NSDictionary *extended = [self stateAfter:^BOOL(NSDictionary *candidate) {
        id range = candidate[@"ios_input"][@"selected_range"];
        return [range isKindOfClass:NSDictionary.class] && [range[@"length"] integerValue] > 6;
    }];
    XCTAssertGreaterThan([extended[@"ios_input"][@"selected_range"][@"length"] integerValue], 6);

    XCUIElement *editable = [self textEntryWithLabel:@"Editable sibling"];
    XCTAssertTrue([editable waitForExistenceWithTimeout:3]);
    [editable tap];
    NSDictionary *editableFocused = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return ![candidate[@"ios_input"][@"suppressed_keyboard"] boolValue];
    }];
    XCTAssertEqualObjects(editable.value, @"Ada", @"A deferred readonly selection must not mutate the newly focused editable field.");
    XCTAssertFalse([editableFocused[@"ios_input"][@"suppressed_keyboard"] boolValue]);
    XCUIElement *save = self.app.buttons[@"Save readonly profile"];
    [self revealCalendarElement:save];
    [save tap];
    NSDictionary *saved = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"events"] count] > 0; }];
    XCTAssertEqualObjects([saved[@"events"] lastObject][@"value"][@"formData"][@"note"], @"Caller readonly note");
    XCTAssertEqualObjects([saved[@"events"] lastObject][@"value"][@"formData"][@"name"], @"Ada");
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = @"account-readonly-native-selection"; screen.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:screen];
}

- (void)testNativeTagRemoveHasATouchTargetAndEmitsItsRawValue {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"data/Tag", @"SDUI_INPUT_PROPS": @"{\"tagRows\":[[{\"label\":\"Research\",\"value\":\"research\"},{\"label\":\"Design\",\"value\":\"raw-design\",\"removable\":true}]]}" }];
    XCUIElement *remove = self.app.buttons[@"Remove Design"];
    XCTAssertTrue([remove waitForExistenceWithTimeout:5]);
    XCTAssertTrue(remove.isHittable);
    XCTAssertGreaterThanOrEqual(remove.frame.size.width, 48.);
    XCTAssertGreaterThanOrEqual(remove.frame.size.height, 48.);
    [[[remove coordinateWithNormalizedOffset:CGVectorMake(0, 0.5)] coordinateWithOffset:CGVectorMake(-20., 0.)] tap];
    XCTAssertEqual([[self state][@"events"] count], 0U);
    [remove tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"events"] count] > 0; }];
    XCTAssertEqual([state[@"events"] count], 1U);
    NSDictionary *event = [state[@"events"] lastObject];
    XCTAssertEqualObjects(event[@"event"], @"tag-remove");
    XCTAssertEqualObjects(event[@"value"], (@{ @"value": @"raw-design" }));
    XCTAssertFalse(remove.exists);
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = @"tag-native-remove-target"; screen.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:screen];
}

- (void)testNativeCrashReporterPreservesCallerTitleAndCustomActions {
    NSDictionary *props = @{ @"label": @"Caller quit unexpectedly", @"content": @"Caller summary stays separate from the report.", @"value": @"Caller report body", @"details": @YES, @"copyAction": @"copy-caller", @"action": @"send-caller", @"actionLabel": @"Send caller report", @"dismissAction": @"dismiss-caller" };
    NSData *data = [NSJSONSerialization dataWithJSONObject:props options:0 error:nil];
    NSString *json = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"shell/CrashReporter", @"SDUI_INPUT_PROPS": json }];
    XCUIElement *title = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Caller quit unexpectedly"]].firstMatch;
    XCTAssertTrue([title waitForExistenceWithTimeout:5]);
    XCTAssertEqualObjects(title.label, @"Caller quit unexpectedly");
    XCUIElement *hide = self.app.buttons[@"Hide report"];
    [self revealCalendarElement:hide];
    [hide tap];
    XCTAssertTrue([self.app.buttons[@"Show report"] waitForExistenceWithTimeout:3]);
    XCUIElement *send = self.app.buttons[@"Send caller report"];
    [self revealCalendarElement:send];
    [send tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"events"] count] > 0; }];
    XCTAssertEqual([state[@"events"] count], 1U);
    XCTAssertEqualObjects([state[@"events"] lastObject][@"event"], @"ely:action");
    XCTAssertEqualObjects([state[@"events"] lastObject][@"value"], (@{ @"action": @"send-caller", @"text": @"Caller report body" }));
    XCUIElement *dismiss = self.app.buttons[@"Don't send"];
    [self revealCalendarElement:dismiss];
    [dismiss tap];
    state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"events"] count] == 2; }];
    XCTAssertEqualObjects([state[@"events"] lastObject][@"value"], @"dismiss-caller");
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = @"crash-caller-title-and-actions"; screen.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:screen];
}

- (void)testNativeProfileEditorSavesRealKeyboardChanges {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"account/ProfileEditor", @"SDUI_INPUT_PROPS": @"{\"action\":\"save-caller-profile\",\"actionLabel\":\"Store profile\",\"fields\":[{\"name\":\"name\",\"label\":\"Caller name\",\"value\":\"Ada\",\"required\":true},{\"name\":\"bio\",\"label\":\"Caller notes\",\"value\":\"Notes\",\"type\":\"textarea\"}]}" }];
    XCUIElement *name = [self textEntryWithLabel:@"Caller name"];
    XCTAssertTrue([name waitForExistenceWithTimeout:5]);
    XCTAssertTrue(name.isHittable);
    [name tap];
    [self tapVisibleKey:@"x"];
    NSString *edited = name.value;
    XCTAssertTrue([edited isKindOfClass:NSString.class]);
    XCTAssertTrue([edited containsString:@"x"]);
    XCUIElement *save = self.app.buttons[@"Store profile"];
    [self revealCalendarElement:save];
    XCTAssertTrue(save.isHittable);
    [save tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isKindOfClass:NSDictionary.class]
                && [event[@"value"][@"action"] isEqual:@"save-caller-profile"]) return YES;
        }
        return NO;
    }];
    NSDictionary *payload = nil;
    for (NSDictionary *event in state[@"events"]) {
        if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isKindOfClass:NSDictionary.class]
            && [event[@"value"][@"action"] isEqual:@"save-caller-profile"]) payload = event[@"value"];
    }
    XCTAssertNotNil(payload);
    XCTAssertEqualObjects(payload[@"formData"][@"name"], edited);
    XCTAssertEqualObjects(payload[@"formData"][@"bio"], @"Notes");
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = @"profile-real-keyboard-save"; screen.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:screen];
    XCTAttachment *savedState = [XCTAttachment attachmentWithString:state.description];
    savedState.name = @"profile-real-keyboard-save-state"; savedState.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:savedState];
}

- (void)testNativeChartExposesItsConfiguredAccessibilityLabel {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"charts/DonutChart", @"SDUI_INPUT_PROPS": @"{\"ariaLabel\":\"Store mix\",\"caption\":\"Quarterly mix\",\"viewBox\":\"0 0 100 100\",\"segments\":[{\"label\":\"Alpha\",\"path\":\"M0 0L100 0L100 100Z\"}]}" }];
    XCUIElement *graphic = self.app.images[@"Store mix"];
    XCTAssertTrue([graphic waitForExistenceWithTimeout:5]);
    XCTAssertGreaterThan(graphic.frame.size.width, 0);
    XCTAssertGreaterThan(graphic.frame.size.height, 0);
    XCUIScreenshot *screenshot = self.app.screenshot;
    NSUInteger coloredPixels = [self coloredPixelsInRect:graphic.frame screenshot:screenshot];
    NSUInteger minimumPixels = (NSUInteger)ceil(CGRectGetWidth(graphic.frame) * CGRectGetHeight(graphic.frame) * 0.02);
    XCTAssertGreaterThan(coloredPixels, minimumPixels,
        @"The configured DonutChart segment must paint a substantial colored region.");
}

- (void)testNativePrintPreviewSubmitsItsConfiguredCopyCount {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"catalogue-review", @"SDUI_FIXTURE_INDEX": @"700" }];
    XCUIElement *print = self.app.buttons[@"Print"];
    XCTAssertTrue([print waitForExistenceWithTimeout:5]);
    XCTAssertTrue(print.isHittable);
    [print tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"node_id"] isEqual:@"fixture"] && [event[@"event"] isEqual:@"ely:action"]
                && [event[@"value"] isKindOfClass:NSDictionary.class] && [event[@"value"][@"print"] integerValue] == 2) return YES;
        }
        return NO;
    }];
    NSUInteger matches = 0;
    for (NSDictionary *event in state[@"events"]) {
        if ([event[@"node_id"] isEqual:@"fixture"] && [event[@"event"] isEqual:@"ely:action"]
            && [event[@"value"] isKindOfClass:NSDictionary.class] && [event[@"value"][@"print"] integerValue] == 2) matches++;
    }
    XCTAssertEqual(matches, 1U);
}

- (void)revealCalendarElement:(XCUIElement *)element {
    for (NSUInteger attempt = 0; attempt < 16; attempt++) {
        NSDictionary *state = [self state];
        CGFloat top = [state[@"scroll"][@"top"] doubleValue];
        CGFloat bottom = MIN(top + [state[@"scroll"][@"height"] doubleValue], [self visibleBottomForState:state]);
        XCTAssertGreaterThan(bottom - top, 100.0);
        CGRect frame = element.exists ? element.frame : CGRectZero;
        if (element.exists && CGRectGetMinY(frame) >= top && CGRectGetMaxY(frame) <= bottom) return;
        CGFloat x = CGRectGetMidX(self.app.frame);
        CGFloat fromY = bottom - 20.0;
        CGFloat toY = top + 30.0;
        if (element.exists && CGRectGetMidY(frame) < top) { CGFloat temporary = fromY; fromY = toY; toY = temporary; }
        XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
        [[origin coordinateWithOffset:CGVectorMake(x, fromY)] pressForDuration:0.05 thenDragToCoordinate:[origin coordinateWithOffset:CGVectorMake(x, toY)]];
    }
    XCTFail(@"The calendar control must be reachable inside the real scroll viewport.");
}

- (void)revealRootGutterElement:(XCUIElement *)element {
    for (NSUInteger attempt = 0; attempt < 20; attempt++) {
        NSDictionary *state = [self state];
        CGFloat top = MAX([state[@"scroll"][@"top"] doubleValue], CGRectGetMinY(self.app.frame));
        CGFloat bottom = MIN([state[@"scroll"][@"top"] doubleValue] + [state[@"scroll"][@"height"] doubleValue], [self visibleBottomForState:state]);
        CGRect frame = element.exists ? element.frame : CGRectZero;
        BOOL fits = CGRectGetHeight(frame) <= bottom - top - 24.0;
        BOOL positioned = fits ? CGRectGetMinY(frame) >= top + 2.0 && CGRectGetMaxY(frame) <= bottom - 2.0
            : CGRectGetMidY(frame) >= top && CGRectGetMidY(frame) <= bottom;
        if (element.exists && positioned) return;
        CGFloat shift = element.exists ? (fits
            ? (CGRectGetMinY(frame) < top + 2.0 ? top + 4.0 - CGRectGetMinY(frame) : bottom - 4.0 - CGRectGetMaxY(frame))
            : (top + bottom) / 2.0 - CGRectGetMidY(frame)) : -(bottom - top) / 2.0;
        CGFloat distance = MIN(MAX(fabs(shift), 20.0), (bottom - top - 48.0) * 0.65);
        BOOL above = shift > 0.0;
        // Stay above the iPad window-resize corner while using the root gutter.
        CGFloat fromY = above ? top + 24.0 : bottom - 72.0;
        CGFloat toY = above ? fromY + distance : fromY - distance;
        CGRect appFrameBefore = self.app.frame;
        NSLog(@"SDUI_ROOT_REVEAL attempt=%lu label=%@ frame=%@ top=%.2f bottom=%.2f shift=%.2f rootY=%.2f",
            (unsigned long)attempt, element.exists ? element.label : @"<not yet materialized>", NSStringFromCGRect(frame), top, bottom, shift, [state[@"scroll"][@"y"] doubleValue]);
        XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
        CGFloat gutter = CGRectGetMinX(self.app.frame) + 8.0;
        [[origin coordinateWithOffset:CGVectorMake(gutter, fromY)] pressForDuration:0.05
            thenDragToCoordinate:[origin coordinateWithOffset:CGVectorMake(gutter, toY)]
            withVelocity:150.0 thenHoldForDuration:0.2];
        CGRect appFrameAfter = self.app.frame;
        XCTAssertEqualWithAccuracy(CGRectGetWidth(appFrameAfter), CGRectGetWidth(appFrameBefore), 1.0,
            @"A root-scroll gesture must preserve the app window width.");
        XCTAssertEqualWithAccuracy(CGRectGetHeight(appFrameAfter), CGRectGetHeight(appFrameBefore), 1.0,
            @"A root-scroll gesture must preserve the app window height.");
    }
    XCTFail(@"The target must be reachable through the root scroll gutter: %@", element.label);
}

- (void)testNativeCalendarEditorEditsAndSavesTheCurrentNamedDraft {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"calendar/EventEditor", @"SDUI_INPUT_PROPS": @"{\"title\":\"Calendar test\",\"location\":\"Room 4\",\"start\":\"2026-10-12T09:00\",\"end\":\"2026-10-12T10:00\",\"timezone\":\"UTC\",\"frequency\":\"Never\",\"showCancel\":true,\"showDelete\":true}" }];
    XCUIElement *title = [self textEntryWithLabel:@"Title"];
    XCTAssertTrue([title waitForExistenceWithTimeout:5]);
    XCTAssertTrue(title.isHittable);
    NSString *before = title.value;
    [title tap];
    [self tapVisibleKey:@"x"];
    NSDictionary *changed = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"change"] && [event[@"value"] isKindOfClass:NSDictionary.class]
                && [event[@"value"][@"name"] isEqual:@"title"] && ![event[@"value"][@"value"] isEqual:before]) return YES;
        }
        return NO;
    }];
    NSString *edited = title.value;
    XCTAssertTrue([edited isKindOfClass:NSString.class]);
    XCTAssertNotEqualObjects(edited, before);
    BOOL didChange = NO;
    for (NSDictionary *event in changed[@"events"]) {
        if ([event[@"event"] isEqual:@"change"] && [event[@"value"] isKindOfClass:NSDictionary.class]
            && [event[@"value"][@"name"] isEqual:@"title"] && [event[@"value"][@"value"] isEqual:edited]) didChange = YES;
    }
    XCTAssertTrue(didChange);
    XCTAttachment *editing = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    editing.name = @"calendar-real-keyboard-edit"; editing.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:editing];
    XCUIElement *save = self.app.buttons[@"Save"];
    [self revealCalendarElement:save];
    XCTAssertTrue(save.isHittable);
    XCTAssertTrue(save.enabled);
    [save tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isKindOfClass:NSDictionary.class]
                && [event[@"value"][@"action"] isEqual:@"save-event"]) return YES;
        }
        return NO;
    }];
    NSDictionary *saved = nil;
    for (NSDictionary *event in state[@"events"]) {
        if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isKindOfClass:NSDictionary.class]
            && [event[@"value"][@"action"] isEqual:@"save-event"]) saved = event[@"value"];
    }
    XCTAssertNotNil(saved);
    XCTAssertEqualObjects(saved[@"formData"][@"title"], edited);
    XCTAssertEqualObjects(saved[@"formData"][@"location"], @"Room 4");
    XCTAssertEqualObjects(saved[@"formData"][@"frequency"], @"Never");
    XCTAttachment *savedScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    savedScreen.name = @"calendar-saved-draft"; savedScreen.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:savedScreen];
    XCTAttachment *savedState = [XCTAttachment attachmentWithString:state.description];
    savedState.name = @"calendar-saved-state"; savedState.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:savedState];
}

- (void)testNativeCalendarEditorDisabledControlsRemainInert {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"calendar/EventEditor", @"SDUI_INPUT_PROPS": @"{\"title\":\"Locked calendar\",\"start\":\"2026-10-12T09:00\",\"end\":\"2026-10-12T10:00\",\"timezone\":\"UTC\",\"disabled\":true,\"showCancel\":true,\"showDelete\":true,\"reminders\":[1,1440]}" }];
    XCUIElement *title = [self textEntryWithLabel:@"Title"];
    XCTAssertTrue([title waitForExistenceWithTimeout:5]);
    XCTAssertFalse(title.enabled);
    for (NSString *name in @[@"Save", @"Cancel", @"Delete"]) {
        XCUIElement *button = self.app.buttons[name];
        [self revealCalendarElement:button];
        XCTAssertFalse(button.enabled);
        CGRect frame = button.frame;
        [[[self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)] coordinateWithOffset:CGVectorMake(CGRectGetMidX(frame), CGRectGetMidY(frame))] tap];
    }
    NSDictionary *state = [self state];
    XCTAssertEqual([state[@"events"] count], 0U);
    XCTAssertFalse([state[@"keyboard_visible"] boolValue]);
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = @"calendar-disabled-actions"; screen.lifetime = XCTAttachmentLifetimeKeepAlways; [self addAttachment:screen];
}

- (void)testNativeQuickOpenSkipsDisabledRowsAndEmitsSelectedRawValue {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"navigation/QuickOpen", @"SDUI_INPUT_PROPS": @"{\"label\":\"Open test\",\"items\":[{\"label\":\"Blocked\",\"value\":\"blocked\",\"disabled\":true},{\"label\":\"Selected\",\"value\":\"selected\",\"selected\":true},{\"label\":\"Other\",\"value\":\"other\"}]}" }];
    XCUIElement *trigger = self.app.buttons[@"Open test"];
    XCTAssertTrue([trigger waitForExistenceWithTimeout:5]);
    XCTAssertTrue(trigger.isHittable);
    [trigger tap];
    NSDictionary *opened = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"change"] && [event[@"value"] isEqual:@YES]) return YES;
        }
        return NO;
    }];
    XCTAttachment *openedScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    openedScreen.name = @"quick-open-opened";
    openedScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:openedScreen];
    XCTAttachment *openedState = [XCTAttachment attachmentWithString:opened.description];
    openedState.name = @"quick-open-opened-state";
    openedState.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:openedState];
    XCUIElement *blocked = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Blocked"]].firstMatch;
    XCTAssertTrue([blocked waitForExistenceWithTimeout:5]);
    XCTAssertTrue(blocked.isHittable);
    [blocked tap];
    NSDictionary *afterBlocked = [self state];
    for (NSDictionary *event in afterBlocked[@"events"]) XCTAssertFalse([event[@"event"] isEqual:@"ely:action"]);
    XCUIElement *selected = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Selected"]].firstMatch;
    XCTAssertTrue([selected waitForExistenceWithTimeout:5]);
    XCTAssertTrue(selected.isHittable);
    [selected tap];
    NSDictionary *picked = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isEqual:@"selected"]) return YES;
        }
        return NO;
    }];
    BOOL didPick = NO;
    for (NSDictionary *event in picked[@"events"]) {
        if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isEqual:@"selected"]) didPick = YES;
    }
    XCTAssertTrue(didPick, @"Selecting the enabled row must emit its exact raw value.");
    XCTAttachment *pickedScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    pickedScreen.name = @"quick-open-selected";
    pickedScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:pickedScreen];
    XCTAttachment *pickedState = [XCTAttachment attachmentWithString:picked.description];
    pickedState.name = @"quick-open-selected-state";
    pickedState.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:pickedState];
}

- (void)testNativeTabsIgnoreDisabledItemsAndRootDisabledState {
    NSString *props = @"{\"items\":[{\"label\":\"First\",\"value\":\"first\"},{\"label\":\"Second\",\"value\":\"second\",\"selected\":true},{\"label\":\"Third\",\"value\":\"third\",\"disabled\":true}]}";
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"navigation/Tabs", @"SDUI_INPUT_PROPS": props }];
    XCUIElement *third = self.app.buttons[@"Third"];
    XCTAssertTrue([third waitForExistenceWithTimeout:5]);
    XCTAssertTrue(third.isHittable);
    [third tap];
    XCTAssertEqual([[self state][@"events"] count], 0U);
    XCUIElement *first = self.app.buttons[@"First"];
    XCTAssertTrue([first waitForExistenceWithTimeout:5]);
    XCTAssertTrue(first.isHittable);
    [first tap];
    NSDictionary *changed = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"change"] && [event[@"value"] isEqual:@"first"]) return YES;
        }
        return NO;
    }];
    XCTAssertEqualObjects(changed[@"values"][@"settings-input"], @"first");
    XCTAttachment *changedScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    changedScreen.name = @"tabs-first-selected";
    changedScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:changedScreen];
    XCTAttachment *changedState = [XCTAttachment attachmentWithString:changed.description];
    changedState.name = @"tabs-first-selected-state";
    changedState.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:changedState];
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"navigation/Tabs", @"SDUI_INPUT_PROPS": @"{\"disabled\":true,\"items\":[{\"label\":\"First\",\"value\":\"first\"},{\"label\":\"Second\",\"value\":\"second\",\"selected\":true},{\"label\":\"Third\",\"value\":\"third\",\"disabled\":true}]}" }];
    first = self.app.buttons[@"First"];
    XCTAssertTrue([first waitForExistenceWithTimeout:5]);
    XCTAssertTrue(first.isHittable);
    [first tap];
    NSDictionary *rootDisabled = [self state];
    XCTAssertEqual([rootDisabled[@"events"] count], 0U);
    XCTAttachment *rootDisabledScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    rootDisabledScreen.name = @"tabs-root-disabled";
    rootDisabledScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:rootDisabledScreen];
    XCTAttachment *rootDisabledState = [XCTAttachment attachmentWithString:rootDisabled.description];
    rootDisabledState.name = @"tabs-root-disabled-state";
    rootDisabledState.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:rootDisabledState];
}

- (void)testNativeSettingsSectionsAndSaveUseNamedValues {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"catalogue-review", @"SDUI_FIXTURE_INDEX": @"835" }];
    XCTAssertTrue([self.app.staticTexts[@"Font size"] waitForExistenceWithTimeout:5]);
    XCUIElement *files = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Files"]].firstMatch;
    XCTAssertTrue([files waitForExistenceWithTimeout:5]);
    XCTAssertTrue(files.isHittable);
    [files tap];
    XCTAssertTrue([self.app.staticTexts[@"Tab size"] waitForExistenceWithTimeout:5]);
    XCUIElement *save = self.app.buttons[@"Save settings"];
    for (NSUInteger attempt = 0; attempt < 8 && !save.isHittable; attempt++) [self.app swipeUp];
    XCTAssertTrue(save.isHittable);
    [save tap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isKindOfClass:NSDictionary.class]
                && [event[@"value"][@"action"] isEqual:@"operate"]) return YES;
        }
        return NO;
    }];
    NSDictionary *saved;
    for (NSDictionary *event in state[@"events"]) {
        if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isKindOfClass:NSDictionary.class]
            && [event[@"value"][@"action"] isEqual:@"operate"]) saved = event[@"value"];
    }
    XCTAssertNotNil(saved);
    XCTAssertEqualObjects(saved[@"formData"][@"fontSize"], @"14");
    XCTAssertEqualObjects(saved[@"formData"][@"language"], @"go");
    XCTAssertEqualObjects(saved[@"formData"][@"tabSize"], @"2");
}

- (void)testNativeSettingsTextChangesAndStaysAboveKeyboard {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"catalogue-review", @"SDUI_FIXTURE_INDEX": @"835" }];
    // AccessKit exposes a virtual text input as a text-entry element on UIKit.
    XCUIElement *language = [self textEntryWithLabel:@"Language"];
    XCTAssertTrue([language waitForExistenceWithTimeout:5]);
    XCTAssertTrue(language.isHittable);
    [language tap];
    [self tapVisibleKey:@"x"];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"change"] && [event[@"value"] isKindOfClass:NSDictionary.class]
                && [event[@"value"][@"name"] isEqual:@"language"]
                && [event[@"value"][@"value"] isKindOfClass:NSString.class]
                && [event[@"value"][@"value"] containsString:@"x"]) return YES;
        }
        return NO;
    }];
    BOOL changed = NO;
    for (NSDictionary *event in state[@"events"]) {
        if ([event[@"event"] isEqual:@"change"] && [event[@"value"] isKindOfClass:NSDictionary.class]
            && [event[@"value"][@"name"] isEqual:@"language"]
            && [event[@"value"][@"value"] isKindOfClass:NSString.class]
            && [event[@"value"][@"value"] containsString:@"x"]) changed = YES;
    }
    XCTAssertTrue(changed, @"Free-text settings must emit their current string value.");
    XCTAssertLessThanOrEqual(CGRectGetMaxY(language.frame), [self visibleBottomForState:state] + 1.0);
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    screen.name = @"settings-language-above-keyboard";
    screen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:screen];
    XCTAttachment *savedState = [XCTAttachment attachmentWithString:state.description];
    savedState.name = @"settings-language-above-keyboard-state";
    savedState.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:savedState];
}

- (void)assertSignaturePNGContainsInk:(NSString *)value surface:(CGRect)surface {
    NSString *prefix = @"data:image/png;base64,";
    XCTAssertTrue([value hasPrefix:prefix]);
    NSData *data = [[NSData alloc] initWithBase64EncodedString:[value substringFromIndex:prefix.length] options:0];
    UIImage *image = [UIImage imageWithData:data];
    XCTAssertNotNil(image);
    CGImageRef cgImage = image.CGImage;
    XCTAssertNotEqual(cgImage, NULL);
    size_t width = CGImageGetWidth(cgImage), height = CGImageGetHeight(cgImage);
    XCTAssertGreaterThan(width, 0U);
    XCTAssertGreaterThan(height, 0U);
    XCTAssertLessThanOrEqual(fabs((double)width - surface.size.width), 4.0);
    XCTAssertLessThanOrEqual(fabs((double)height - surface.size.height), 4.0);
    NSMutableData *pixels = [NSMutableData dataWithLength:width * height * 4];
    CGColorSpaceRef colorSpace = CGColorSpaceCreateDeviceRGB();
    CGContextRef context = CGBitmapContextCreate(pixels.mutableBytes, width, height, 8, width * 4, colorSpace, kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big);
    CGColorSpaceRelease(colorSpace);
    XCTAssertNotEqual(context, NULL);
    CGContextDrawImage(context, CGRectMake(0, 0, width, height), cgImage);
    CGContextRelease(context);
    const unsigned char *bytes = pixels.bytes;
    BOOL ink = NO;
    for (size_t index = 3; index < pixels.length; index += 4) {
        if (bytes[index] > 0) { ink = YES; break; }
    }
    XCTAssertTrue(ink, @"The actual touch stroke must produce nontransparent PNG pixels.");
}

- (void)testNativeSignatureTouchExportsInkAndClearRemovesIt {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"forms/SignaturePad", @"SDUI_INPUT_PROPS": @"{\"name\":\"signature\",\"label\":\"Signature test\",\"placeholder\":\"Type signature\"}" }];
    XCUIElement *pad = self.app.images[@"Signature test"];
    XCTAssertTrue([pad waitForExistenceWithTimeout:5]);
    XCTAssertTrue(pad.isHittable);
    CGRect frame = pad.frame;
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    XCUICoordinate *start = [origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(frame) + frame.size.width * 0.12, CGRectGetMinY(frame) + frame.size.height * 0.25)];
    XCUICoordinate *end = [origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(frame) + frame.size.width * 0.86, CGRectGetMinY(frame) + frame.size.height * 0.75)];
    [start pressForDuration:0.1 thenDragToCoordinate:end];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"values"][@"settings-input"] hasPrefix:@"data:image/png;base64,"]; }];
    [self assertSignaturePNGContainsInk:state[@"values"][@"settings-input"] surface:frame];
    XCUIElement *clear = self.app.buttons[@"Clear"];
    XCTAssertTrue([clear waitForExistenceWithTimeout:5]);
    XCTAssertTrue(clear.isHittable);
    [clear tap];
    state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"values"][@"settings-input"] isEqual:@""]; }];
    XCTAssertEqualObjects(state[@"values"][@"settings-input"], @"");
}

- (void)testNativeSignatureTypingAndDisabledState {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"forms/SignaturePad", @"SDUI_INPUT_PROPS": @"{\"name\":\"signature\",\"label\":\"Signature test\",\"placeholder\":\"Type signature\"}" }];
    XCUIElement *typed = [self textEntryWithLabel:@"settings-input"];
    XCTAssertTrue([typed waitForExistenceWithTimeout:5]);
    XCTAssertTrue(typed.isHittable);
    [typed tap];
    [self tapVisibleKey:@"A"];
    [self tapVisibleKey:@"d"];
    [self tapVisibleKey:@"a"];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) { return [candidate[@"values"][@"settings-input"] isEqual:@"Ada"]; }];
    XCTAssertEqualObjects(state[@"values"][@"settings-input"], @"Ada");
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"forms/SignaturePad", @"SDUI_INPUT_PROPS": @"{\"name\":\"signature\",\"label\":\"Signature test\",\"value\":\"Locked\",\"disabled\":true}" }];
    XCUIElement *pad = self.app.images[@"Signature test"];
    XCTAssertTrue([pad waitForExistenceWithTimeout:5]);
    CGRect frame = pad.frame;
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    [[origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(frame) + frame.size.width * 0.15, CGRectGetMidY(frame))] pressForDuration:0.1 thenDragToCoordinate:[origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(frame) + frame.size.width * 0.85, CGRectGetMidY(frame))]];
    state = [self state];
    XCTAssertEqualObjects(state[@"values"][@"settings-input"], @"Locked");
    XCTAssertEqual([state[@"events"] count], 0U);
    XCTAssertFalse(self.app.buttons[@"Clear"].enabled);
}

- (void)testNativeTypewriterCyclesItsDeclaredGraphemeLines {
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"catalogue-review", @"SDUI_FIXTURE_INDEX": @"2179" }];
    XCUIElement *first = self.app.staticTexts[@"Writing, one grapheme at a time."];
    XCTAssertTrue([first waitForExistenceWithTimeout:8]);
    XCUIElement *next = self.app.buttons[@"Next line"];
    XCTAssertTrue([next waitForExistenceWithTimeout:5]);
    XCTAssertTrue(next.isHittable);
    [next tap];
    XCUIElement *second = self.app.staticTexts[@"中文与 emoji ✨ 也按字形逐个出现。"];
    XCTAssertTrue([second waitForExistenceWithTimeout:8]);
}

- (void)testCapturePausedLargeTypeVisualSamples {
    if ([[self state][@"font_scale"] doubleValue] <= 3.0) {
        XCTSkip(@"Requires the simulator's largest accessibility content size. The configured visual sweep sets and restores that OS preference.");
    }
    [self captureFixtureIndices:@[@82, @858, @929, @1091, @1992, @2138, @2164]];
    XCTAssertGreaterThan([[self state][@"font_scale"] doubleValue], 3.0);
}

- (void)testThemeAndReducedMotionEnvironmentAreReported {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"controls", @"SDUI_THEME": @"dark", @"SDUI_REDUCED_MOTION": @"1",
    }];
    NSDictionary *state = [self state];
    XCTAssertEqualObjects(state[@"theme"], @"dark");
    XCTAssertEqualObjects(state[@"kit_theme"], @"dark");
    XCTAssertEqualObjects(state[@"reduced_motion"], @YES);
}

- (void)testNativeFileExplorerColumnsNestedVerticalScrollReachesLastRawFilename {
    NSString *lastName = @"zz-scroll-final.raw";
    NSString *props = @"{\"fileView\":\"columns\",\"path\":\"Home\",\"directoryEntries\":[{\"name\":\"entry-00.txt\",\"bytes\":1,\"size\":\"1 B\"},{\"name\":\"entry-01.txt\",\"bytes\":1,\"size\":\"1 B\"},{\"name\":\"entry-02.txt\",\"bytes\":1,\"size\":\"1 B\"},{\"name\":\"entry-03.txt\",\"bytes\":1,\"size\":\"1 B\"},{\"name\":\"entry-04.txt\",\"bytes\":1,\"size\":\"1 B\"},{\"name\":\"entry-05.txt\",\"bytes\":1,\"size\":\"1 B\"},{\"name\":\"entry-06.txt\",\"bytes\":1,\"size\":\"1 B\"},{\"name\":\"entry-07.txt\",\"bytes\":1,\"size\":\"1 B\"},{\"name\":\"entry-08.txt\",\"bytes\":1,\"size\":\"1 B\"},{\"name\":\"zz-scroll-final.raw\",\"bytes\":1,\"size\":\"1 B\"}]}";
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"files/FileExplorer", @"SDUI_INPUT_PROPS": props }];
    XCTAssertEqualObjects([self state][@"error"], NSNull.null);
    XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *first = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"entry-00.txt"]] firstMatch];
    XCUIElement *last = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", lastName]] firstMatch];
    XCTAssertTrue([first waitForExistenceWithTimeout:5]);
    XCTAssertTrue([last waitForExistenceWithTimeout:5]);
    XCTAssertTrue(first.isHittable);
    XCTAssertFalse(last.isHittable, @"The final row must begin below the nested Columns viewport.");
    NSDictionary *before = [self state];
    XCTAttachment *beforeScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    beforeScreen.name = @"file-explorer-columns-before-inner-scroll";
    beforeScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:beforeScreen];
    CGRect firstFrame = first.frame;
    CGFloat columnX = CGRectGetMidX(firstFrame);
    CGFloat lowerY = MIN(CGRectGetMaxY(firstFrame) + 100.0, CGRectGetMaxY(self.app.frame) - 40.0);
    CGFloat upperY = MAX(CGRectGetMidY(firstFrame) + 15.0, CGRectGetMinY(self.app.frame) + 40.0);
    XCTAssertGreaterThan(lowerY, upperY);
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    for (NSUInteger attempt = 0; attempt < 6 && !last.isHittable; attempt++) {
        XCUICoordinate *start = [origin coordinateWithOffset:CGVectorMake(columnX, lowerY)];
        XCUICoordinate *end = [origin coordinateWithOffset:CGVectorMake(columnX, upperY)];
        [start pressForDuration:0.1 thenDragToCoordinate:end];
    }
    XCTAssertTrue(last.isHittable, @"A vertical drag inside the Columns list must reveal the final row.");
    NSDictionary *afterDrag = [self state];
    XCTAssertEqualWithAccuracy([afterDrag[@"scroll"][@"y"] doubleValue], [before[@"scroll"][@"y"] doubleValue], 1.0,
        @"The drag must move the nested column list, not the catalogue root page.");
    XCTAttachment *afterScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    afterScreen.name = @"file-explorer-columns-after-inner-scroll";
    afterScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:afterScreen];
    [last tap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"ely:action"]
                && [event[@"value"] isEqual:@{ @"action": @"select-file", @"path": lastName }]) return YES;
        }
        return NO;
    }];
    BOOL emittedRawFilename = NO;
    for (NSDictionary *event in selected[@"events"]) {
        if ([event[@"event"] isEqual:@"ely:action"]
            && [event[@"value"] isEqual:@{ @"action": @"select-file", @"path": lastName }]) emittedRawFilename = YES;
    }
    XCTAssertTrue(emittedRawFilename, @"The revealed final file row must emit its exact raw filename as its fallback path.");
}

- (void)testNativeFileExplorerListRootPageScrollReachesLastRawFilename {
    NSString *lastName = @"zz-scroll-final.raw";
    NSMutableArray<NSDictionary *> *entries = [NSMutableArray array];
    for (NSUInteger index = 0; index < 23; index++) {
        [entries addObject:@{ @"name": [NSString stringWithFormat:@"entry-%02lu.txt", (unsigned long)index], @"bytes": @1, @"size": @"1 B" }];
    }
    [entries addObject:@{ @"name": lastName, @"bytes": @1, @"size": @"1 B" }];
    NSData *data = [NSJSONSerialization dataWithJSONObject:@{ @"fileView": @"list", @"path": @"Home", @"directoryEntries": entries }
                                                   options:0
                                                     error:nil];
    NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"files/FileExplorer", @"SDUI_INPUT_PROPS": props }];
    XCTAssertEqualObjects([self state][@"error"], NSNull.null);
    XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *first = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"entry-00.txt"]] firstMatch];
    XCUIElement *last = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", lastName]] firstMatch];
    XCTAssertTrue([first waitForExistenceWithTimeout:5]);
    XCTAssertTrue([last waitForExistenceWithTimeout:5]);
    XCTAssertTrue(first.isHittable);
    XCTAssertFalse(last.isHittable, @"The final row must begin below the root page viewport.");
    NSDictionary *before = [self state];
    XCTAssertGreaterThan([before[@"scroll"][@"max_y"] doubleValue], -[before[@"scroll"][@"y"] doubleValue]);
    [self revealCalendarElement:last];
    XCTAssertTrue(last.isHittable, @"Root-page scrolling must reveal the final List row.");
    NSDictionary *afterDrag = [self state];
    XCTAssertLessThan([afterDrag[@"scroll"][@"y"] doubleValue], [before[@"scroll"][@"y"] doubleValue]);
    XCTAssertLessThanOrEqual(-[afterDrag[@"scroll"][@"y"] doubleValue], [afterDrag[@"scroll"][@"max_y"] doubleValue] + 1.0);
    [last tap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"ely:action"]
                && [event[@"value"] isEqual:@{ @"action": @"select-file", @"path": lastName }]) return YES;
        }
        return NO;
    }];
    BOOL emittedRawFilename = NO;
    for (NSDictionary *event in selected[@"events"]) {
        if ([event[@"event"] isEqual:@"ely:action"]
            && [event[@"value"] isEqual:@{ @"action": @"select-file", @"path": lastName }]) emittedRawFilename = YES;
    }
    XCTAssertTrue(emittedRawFilename, @"The revealed final file row must emit its exact raw filename as its fallback path.");
}

- (void)testNativeFileExplorerBindsEnabledViewNavigationAndRawPathsToHostEvents {
    NSDictionary *propsObject = @{
        @"fileView": @"list",
        @"path": @"Host Workspace/Current Folder",
        @"breadcrumbs": @[
            @{ @"label": @"Host Workspace", @"value": @"host://workspace" },
            @{ @"label": @"Current Folder", @"value": @"host://workspace/current" }
        ],
        @"directoryEntries": @[
            @{ @"name": @"caller-report.txt", @"value": @"host://workspace/current/caller-report.raw", @"bytes": @128, @"size": @"128 B" },
            @{ @"name": @"known-child", @"value": @"host://workspace/current/known-child.raw", @"folder": @YES }
        ]
    };
    NSData *data = [NSJSONSerialization dataWithJSONObject:propsObject options:0 error:nil];
    NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"files/FileExplorer", @"SDUI_INPUT_PROPS": props }];
    XCTAssertEqualObjects([self state][@"error"], NSNull.null);

    XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *icons = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Icons"]] firstMatch];
    XCUIElement *report = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"caller-report.txt"]] firstMatch];
    XCUIElement *folder = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"known-child"]] firstMatch];
    XCUIElement *rootCrumb = [[self.app.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label CONTAINS %@", @"Host Workspace"]] firstMatch];
    XCTAssertTrue([icons waitForExistenceWithTimeout:5]);
    XCTAssertTrue([report waitForExistenceWithTimeout:5]);
    XCTAssertTrue([folder waitForExistenceWithTimeout:5]);
    XCTAssertTrue([rootCrumb waitForExistenceWithTimeout:5]);

    NSUInteger beforeView = [[self state][@"events"] count];
    [icons tap];
    NSDictionary *viewChanged = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSArray *events = candidate[@"events"];
        return events.count == beforeView + 2
            && [events[events.count - 2][@"event"] isEqual:@"ely:action"]
            && [events[events.count - 2][@"value"] isEqual:@{ @"action": @"set-file-view", @"view": @"icons" }]
            && [events.lastObject[@"event"] isEqual:@"ely:change"]
            && [events.lastObject[@"value"] isEqual:@{ @"name": @"fileView", @"value": @"icons" }];
    }];
    XCTAssertEqual([viewChanged[@"events"] count], beforeView + 2, @"A FileExplorer view switch must not emit legacy duplicate events.");

    NSUInteger beforeSelection = [viewChanged[@"events"] count];
    [report tap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == beforeSelection + 1
            && [[candidate[@"events"] lastObject][@"event"] isEqual:@"ely:action"]
            && [[candidate[@"events"] lastObject][@"value"] isEqual:@{ @"action": @"select-file", @"path": @"host://workspace/current/caller-report.raw" }];
    }];
    XCUIElement *open = self.app.buttons[@"Open"];
    XCTAssertTrue([open waitForExistenceWithTimeout:5]);
    NSUInteger beforeOpen = [selected[@"events"] count];
    [open tap];
    NSDictionary *opened = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == beforeOpen + 1
            && [[candidate[@"events"] lastObject][@"event"] isEqual:@"ely:action"]
            && [[candidate[@"events"] lastObject][@"value"] isEqual:@{ @"action": @"open-file", @"path": @"host://workspace/current/caller-report.raw" }];
    }];

    NSUInteger beforeFolder = [opened[@"events"] count];
    [folder tap];
    NSDictionary *folderSelected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == beforeFolder + 1
            && [[candidate[@"events"] lastObject][@"value"] isEqual:@{ @"action": @"select-file", @"path": @"host://workspace/current/known-child.raw" }];
    }];
    open = self.app.buttons[@"Open"];
    XCTAssertTrue([open waitForExistenceWithTimeout:5]);
    NSUInteger beforeNavigate = [folderSelected[@"events"] count];
    [open tap];
    NSDictionary *navigated = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == beforeNavigate + 1
            && [[candidate[@"events"] lastObject][@"event"] isEqual:@"ely:action"]
            && [[candidate[@"events"] lastObject][@"value"] isEqual:@{ @"action": @"navigate-file-path", @"path": @"host://workspace/current/known-child.raw" }];
    }];

    NSUInteger beforeCrumb = [navigated[@"events"] count];
    [rootCrumb tap];
    NSDictionary *climbed = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == beforeCrumb + 1
            && [[candidate[@"events"] lastObject][@"event"] isEqual:@"ely:action"]
            && [[candidate[@"events"] lastObject][@"value"] isEqual:@{ @"action": @"navigate-file-path", @"path": @"host://workspace" }];
    }];
    XCTAssertEqualObjects([climbed[@"events"] lastObject][@"value"],
        (@{ @"action": @"navigate-file-path", @"path": @"host://workspace" }));
}

- (void)testNativePagedDataTableUsesSuppliedRowsForLocalControlsAndFooter {
    NSMutableArray<NSDictionary *> *rows = [NSMutableArray array];
    for (NSUInteger index = 0; index < 17; index++) {
        NSString *status = index % 2 == 0 ? @"Live" : @"Draft";
        [rows addObject:@{
            @"id": [NSString stringWithFormat:@"owner-%02lu", (unsigned long)index],
            @"cells": @[
                [NSString stringWithFormat:@"Owner %02lu %@", (unsigned long)index, status],
                status,
                [NSString stringWithFormat:@"%lu%%", (unsigned long)(index + 1)],
                [NSString stringWithFormat:@"$%lu", (unsigned long)(100 + index)],
                [NSString stringWithFormat:@"%lu%%", (unsigned long)(index + 2)],
                @"",
                @""
            ],
            @"initials": [NSString stringWithFormat:@"O%lu", (unsigned long)index],
            @"trend": @"0,2 16,8 32,4",
            @"quota": @(40 + index),
            @"growthTone": index % 2 == 0 ? @"positive" : @"negative"
        }];
    }
    NSData *data = [NSJSONSerialization dataWithJSONObject:@{
        @"paged": @YES,
        @"pageSize": @8,
        @"filterColumn": @2,
        @"filterOptions": @[
            @{ @"label": @"Live", @"value": @"Live" },
            @{ @"label": @"Draft", @"value": @"Draft" }
        ],
        @"columns": @[ @{ @"label": @"Owner" }, @{ @"label": @"Status" }, @{ @"label": @"Rate" }, @{ @"label": @"Revenue" }, @{ @"label": @"Growth" }, @{ @"label": @"Trend" }, @{ @"label": @"Quota" } ],
        @"rows": rows,
        @"footer": @[ @"Total: 17", @"Quota: 816" ]
    } options:0 error:nil];
    NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"tables/DataTable",
        @"SDUI_INPUT_PROPS": props
    }];
    XCTAssertEqualObjects([self state][@"error"], NSNull.null);
    XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *owner0 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner: Owner 00 Live"]] firstMatch];
    XCUIElement *owner16 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner: Owner 16 Live"]] firstMatch];
    XCTAssertTrue([owner0 waitForExistenceWithTimeout:5]);
    XCUIElement *footerTotal = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Total: 17"]] firstMatch];
    XCUIElement *footerQuota = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Quota: 816"]] firstMatch];
    XCTAssertTrue([footerTotal waitForExistenceWithTimeout:5]);
    XCTAssertTrue([footerQuota waitForExistenceWithTimeout:5]);
    XCTAssertTrue(owner0.isHittable, @"The first supplied row must be visible on page one.");
    XCTAssertFalse(owner16.isHittable, @"The final supplied row must begin outside page one.");

    XCUIElement *search = [self textEntryWithLabel:@"Search rows"];
    XCTAssertTrue([search waitForExistenceWithTimeout:5], @"The paged table must expose its Search rows control.");
    // Controls precede column headers in the native table accessibility order.
    XCUIElement *status = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Status"]] firstMatch];
    XCTAssertTrue([status waitForExistenceWithTimeout:5], @"The configured filter column must expose its Status control.");
    XCUIElement *pageSize = self.app.otherElements[@"Rows per page"];
    XCTAssertTrue([pageSize waitForExistenceWithTimeout:5], @"The paged table must expose its Rows per page control.");
    XCUIElement *next = self.app.buttons[@"Next page"];
    XCTAssertTrue([next waitForExistenceWithTimeout:5], @"The paged table must expose its Next page control.");

    XCUIElement *selectAll = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Select all rows"]] firstMatch];
    XCUIElement *selectOwner0 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Select Owner 00 Live"]] firstMatch];
    XCTAssertTrue([selectAll waitForExistenceWithTimeout:5]);
    XCTAssertTrue([selectOwner0 waitForExistenceWithTimeout:5]);
    [self revealRootGutterElement:selectOwner0];
    XCTAssertTrue(selectOwner0.isHittable);
    [selectOwner0 tap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"action": @"select-rows", @"count": @1 }];
    }];
    XCTAssertEqualObjects([selected[@"events"] lastObject][@"value"],
        (@{ @"action": @"select-rows", @"count": @1 }));

    [self revealRootGutterElement:next];
    XCTAssertTrue(next.isHittable);
    [next tap];
    NSDictionary *pageTwo = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"action": @"page", @"page": @2, @"pageSize": @8 }];
    }];
    XCUIElement *middleRange = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"9–16 of 17"]].firstMatch;
    XCTAssertTrue([middleRange waitForExistenceWithTimeout:5]);
    XCTAssertEqualObjects([pageTwo[@"events"] lastObject][@"value"],
        (@{ @"action": @"page", @"page": @2, @"pageSize": @8 }));
    [self revealRootGutterElement:next];
    XCTAssertTrue(next.isHittable);
    [next tap];
    NSDictionary *lastPage = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"action": @"page", @"page": @3, @"pageSize": @8 }];
    }];
    XCTAssertTrue(owner16.isHittable, @"Next page must reveal the final supplied row.");
    XCUIElement *lastRange = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"17–17 of 17"]].firstMatch;
    XCTAssertTrue([lastRange waitForExistenceWithTimeout:5]);
    XCTAssertEqualObjects([lastPage[@"events"] lastObject][@"value"],
        (@{ @"action": @"page", @"page": @3, @"pageSize": @8 }));

    [self revealRootGutterElement:pageSize];
    XCTAssertTrue(pageSize.isHittable);
    [pageSize tap];
    XCUIElement *sixteen = [self firstHittable:[[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"16"]]];
    XCTAssertNotNil(sixteen, @"Rows per page must offer the native 16-row choice.");
    [sixteen tap];
    XCUIElement *firstRange = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"1–16 of 17"]].firstMatch;
    XCTAssertTrue([firstRange waitForExistenceWithTimeout:5]);
    XCUIElement *previous = self.app.buttons[@"Previous page"];
    XCTAssertTrue([previous waitForExistenceWithTimeout:5]);
    [self revealRootGutterElement:previous];
    XCTAssertFalse(previous.enabled, @"Changing the page size must reset the primary table to page one.");

    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"tables/DataTable",
        @"SDUI_INPUT_PROPS": props
    }];
    nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    owner0 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner: Owner 00 Live"]] firstMatch];
    owner16 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner: Owner 16 Live"]] firstMatch];
    XCUIElement *owner15 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner: Owner 15 Draft"]] firstMatch];
    XCUIElement *ownerHeader = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner"]] firstMatch];
    XCTAssertTrue([ownerHeader waitForExistenceWithTimeout:5]);
    [self revealRootGutterElement:ownerHeader];
    XCTAssertTrue(ownerHeader.isHittable);
    [ownerHeader tap];
    [ownerHeader tap];
    NSDictionary *sorted = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return owner16.isHittable && owner15.isHittable
            && CGRectGetMinY(owner16.frame) < CGRectGetMinY(owner15.frame);
    }];
    XCTAssertTrue(owner16.isHittable);
    XCTAssertTrue(owner15.isHittable);
    XCTAssertLessThan(CGRectGetMinY(owner16.frame), CGRectGetMinY(owner15.frame),
        @"The actual Owner header must sort the supplied rows in descending order on its second press.");
    XCTAssertNotNil(sorted);

    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"tables/DataTable",
        @"SDUI_INPUT_PROPS": props
    }];
    nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    owner0 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner: Owner 00 Live"]] firstMatch];
    owner16 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner: Owner 16 Live"]] firstMatch];
    status = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Status"]] firstMatch];
    search = [self textEntryWithLabel:@"Search rows"];

    [self revealRootGutterElement:status];
    XCTAssertTrue(status.isHittable);
    [status tap];
    XCUIElement *live = [self firstHittable:[[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Live"]]];
    XCTAssertNotNil(live, @"Status must offer the supplied Live filter value.");
    [live tap];
    XCUIElement *draft = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner: Owner 01 Draft"]] firstMatch];
    NSDictionary *filtered = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return owner0.isHittable && !draft.isHittable
            && [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"action": @"filter", @"column": @2, @"value": @"Live" }];
    }];
    XCTAssertTrue(owner0.isHittable);
    XCTAssertFalse(draft.isHittable, @"The configured Status filter must remove Draft rows.");
    XCTAssertEqualObjects([filtered[@"events"] lastObject][@"value"],
        (@{ @"action": @"filter", @"column": @2, @"value": @"Live" }));

    [self revealRootGutterElement:search];
    XCTAssertTrue(search.isHittable);
    [search tap];
    [self replaceFocusedText:@"Owner 16 Live" existingLength:0];
    NSDictionary *searched = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return owner16.isHittable && !owner0.isHittable;
    }];
    XCTAssertTrue(owner16.isHittable, @"Search rows must keep the supplied matching row.");
    XCTAssertFalse(owner0.isHittable, @"Search rows must remove non-matching supplied rows.");
    XCTAssertNotNil(searched);
}

- (void)testNativeDatasetViewerFiltersSortsPagesAndOpensFullCallerSamples {
    NSMutableArray<NSDictionary *> *samples = [NSMutableArray array];
    for (NSUInteger index = 0; index < 7; index++) {
        [samples addObject:@{
            @"value": [NSString stringWithFormat:@"caller-sample-%02lu", (unsigned long)index],
            @"label": [NSString stringWithFormat:@"Caller prompt %02lu wraps through the supplied dataset detail view.", (unsigned long)index],
            @"content": [NSString stringWithFormat:@"Caller answer %02lu also remains readable after expansion.", (unsigned long)index],
            @"status": index % 2 == 0 ? @"train" : @"validation",
            @"tokens": @[ @10, @2, @1, @20, @3, @11, @4 ][index]
        }];
    }
    NSData *data = [NSJSONSerialization dataWithJSONObject:@{
        @"label": @"Caller dataset filter",
        @"placeholder": @"Find caller samples",
        @"pageSize": @2,
        @"items": samples
    } options:0 error:nil];
    NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"generative/DatasetViewer", @"SDUI_INPUT_PROPS": props }];
    XCTAssertEqualObjects([self state][@"error"], NSNull.null);
    NSDictionary *initialValues = [self state][@"values"];

    XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *filter = [self textEntryWithLabel:@"Caller dataset filter"];
    XCUIElement *expand = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Expand details for caller-sample-00"]] firstMatch];
    XCUIElement *next = self.app.buttons[@"Next page"];
    XCTAssertTrue([filter waitForExistenceWithTimeout:5]);
    XCTAttachment *initialScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    initialScreen.name = @"dataset-viewer-initial-caller-filter-and-placeholder";
    initialScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:initialScreen];
    XCTAssertTrue([expand waitForExistenceWithTimeout:5]);
    [self revealRootGutterElement:expand];
    [expand tap];
    NSDictionary *detailsOpened = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"sample": @"caller-sample-00", @"open": @YES }];
    }];
    XCUIElement *fullPrompt = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Full prompt: Caller prompt 00 wraps through the supplied dataset detail view."]] firstMatch];
    XCUIElement *fullAnswer = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Full answer: Caller answer 00 also remains readable after expansion."]] firstMatch];
    XCTAssertTrue([fullPrompt waitForExistenceWithTimeout:5]);
    XCTAssertTrue([fullAnswer waitForExistenceWithTimeout:5]);
    [self revealRootGutterElement:fullAnswer];
    XCTAssertGreaterThan(CGRectGetWidth(fullPrompt.frame), 0.0);
    XCTAssertGreaterThan(CGRectGetHeight(fullAnswer.frame), 0.0);
    XCTAttachment *detailScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    detailScreen.name = @"dataset-viewer-full-caller-sample-detail";
    detailScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:detailScreen];
    XCUIElement *collapse = expand;
    XCTAssertTrue([collapse waitForExistenceWithTimeout:5]);
    [self revealRootGutterElement:collapse];
    [collapse tap];
    NSDictionary *detailsClosed = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"sample": @"caller-sample-00", @"open": @NO }];
    }];
    XCTAssertEqualObjects([detailsOpened[@"events"] lastObject][@"value"], (@{ @"sample": @"caller-sample-00", @"open": @YES }));
    XCTAssertEqualObjects([detailsClosed[@"events"] lastObject][@"value"], (@{ @"sample": @"caller-sample-00", @"open": @NO }));
    XCTAssertFalse(fullAnswer.exists, @"Collapsing removes the full detail body.");

    [self revealRootGutterElement:next];
    XCTAssertTrue(next.isHittable);
    [next tap];
    NSDictionary *pageTwo = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:change"] && [event[@"value"] isEqual:@{ @"page": @2 }];
    }];
    XCTAssertEqualObjects([pageTwo[@"events"] lastObject][@"value"], (@{ @"page": @2 }));

    XCUIElement *table = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Data table"]] firstMatch];
    XCUIElement *tokens = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Tokens"]] firstMatch];
    XCTAssertTrue([table waitForExistenceWithTimeout:5]);
    XCTAssertTrue([tokens waitForExistenceWithTimeout:5]);
    [self revealNativeTableElement:tokens inTable:table];
    [tokens tap];
    NSDictionary *sorted = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"sorts": @[ @{ @"key": @"tokens", @"direction": @1 } ] }];
    }];
    XCTAssertEqualObjects([sorted[@"events"] lastObject][@"value"], (@{ @"sorts": @[ @{ @"key": @"tokens", @"direction": @1 } ] }));
    XCUIElement *previous = self.app.buttons[@"Previous page"];
    XCTAssertTrue([previous waitForExistenceWithTimeout:5]);
    XCTAssertFalse(previous.enabled, @"Sorting resets DatasetViewer to page one.");
    XCUIElement *tokensOne = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Tokens: 1"]] firstMatch];
    XCUIElement *tokensTwo = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Tokens: 2"]] firstMatch];
    XCTAssertTrue([tokensOne waitForExistenceWithTimeout:5]);
    XCTAssertTrue([tokensTwo waitForExistenceWithTimeout:5]);
    XCTAssertLessThan(CGRectGetMinY(tokensOne.frame), CGRectGetMinY(tokensTwo.frame),
        @"Tokens must use numeric integer ordering rather than caller text ordering.");

    [self revealRootGutterElement:filter];
    NSUInteger eventsBeforeFilter = [[self state][@"events"] count];
    [filter tap];
    [self replaceFocusedText:@"Caller prompt 06" existingLength:0];
    XCUIElement *sampleSix = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Expand details for caller-sample-06"]] firstMatch];
    NSDictionary *filtered = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return sampleSix.exists && [candidate[@"events"] count] == eventsBeforeFilter;
    }];
    XCTAssertTrue(sampleSix.exists);
    XCTAssertEqual([filtered[@"events"] count], eventsBeforeFilter);
    XCTAssertFalse(expand.exists, @"The unmatched first sample must leave the filtered page.");
    [self revealNativeTableElement:sampleSix inTable:table];
    XCTAssertEqualObjects(filtered[@"values"], initialValues, @"DatasetViewer filtering must not change initial node values.");
    XCTAttachment *filterScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    filterScreen.name = @"dataset-viewer-local-filtered-sample";
    filterScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:filterScreen];
}

- (void)testNativeProcessListFiltersSortsSelectionAndRequestsTheSelectedRawPids {
    NSDictionary *propsObject = @{
        @"processes": @[
            @{ @"pid": @17, @"name": @"caller-alpha", @"user": @"caller", @"cpu": @12.5, @"memory": @"48 MB" },
            @{ @"pid": @2, @"name": @"caller-beta", @"user": @"caller", @"cpu": @2.25, @"memory": @"1024 KB" },
            @{ @"pid": @101, @"name": @"caller-gamma", @"user": @"caller", @"cpu": @7.75, @"memory": @"2 MB" }
        ]
    };
    NSData *data = [NSJSONSerialization dataWithJSONObject:propsObject options:0 error:nil];
    NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"terminal/ProcessList", @"SDUI_INPUT_PROPS": props }];
    XCTAssertEqualObjects([self state][@"error"], NSNull.null);

    XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *filter = [self textEntryWithLabel:@"Find a process"];
    XCUIElement *select17 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Select 17"]] firstMatch];
    XCUIElement *end = self.app.buttons[@"End selected with host"];
    XCTAssertTrue([filter waitForExistenceWithTimeout:5]);
    XCTAssertTrue([select17 waitForExistenceWithTimeout:5]);
    [self revealRootGutterElement:select17];
    [select17 tap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"name": @"processes", @"value": @[ @"17" ] }];
    }];
    XCTAssertTrue([end waitForExistenceWithTimeout:5]);
    [self revealRootGutterElement:end];
    [end tap];
    NSDictionary *ended = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:action"]
            && [event[@"value"] isEqual:@{ @"action": @"terminate-processes", @"value": @"", @"formData": NSNull.null, @"values": @[], @"pids": @[ @"17" ] }];
    }];
    XCTAssertEqualObjects([selected[@"events"] lastObject][@"value"], (@{ @"name": @"processes", @"value": @[ @"17" ] }));
    XCTAssertEqualObjects([ended[@"events"] lastObject][@"value"], (@{ @"action": @"terminate-processes", @"value": @"", @"formData": NSNull.null, @"values": @[], @"pids": @[ @"17" ] }));
    XCTAttachment *selectionScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    selectionScreen.name = @"process-list-selected-raw-pid-host-request";
    selectionScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:selectionScreen];

    XCUIElement *table = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Data table"]] firstMatch];
    XCUIElement *cpu = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"CPU %"]] firstMatch];
    XCUIElement *memory = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Memory"]] firstMatch];
    XCTAssertTrue([table waitForExistenceWithTimeout:5]);
    [self revealNativeTableElement:cpu inTable:table];
    [cpu tap];
    NSDictionary *cpuSorted = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"name": @"processSort", @"value": @{ @"column": @4, @"descending": @YES } }];
    }];
    XCTAssertEqualObjects([cpuSorted[@"events"] lastObject][@"value"], (@{ @"name": @"processSort", @"value": @{ @"column": @4, @"descending": @YES } }));
    [self revealNativeTableElement:memory inTable:table];
    [memory tap];
    NSDictionary *memorySorted = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"name": @"processSort", @"value": @{ @"column": @5, @"descending": @YES } }];
    }];
    XCUIElement *memory48 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Memory: 48 MB"]] firstMatch];
    XCUIElement *memory2 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Memory: 2 MB"]] firstMatch];
    XCUIElement *memory1024 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Memory: 1024 KB"]] firstMatch];
    XCTAssertTrue([memory48 waitForExistenceWithTimeout:5]);
    XCTAssertTrue([memory2 waitForExistenceWithTimeout:5]);
    XCTAssertTrue([memory1024 waitForExistenceWithTimeout:5]);
    XCTAssertEqualObjects([memorySorted[@"events"] lastObject][@"value"], (@{ @"name": @"processSort", @"value": @{ @"column": @5, @"descending": @YES } }));
    XCTAssertLessThan(CGRectGetMinY(memory48.frame), CGRectGetMinY(memory2.frame));
    XCTAssertLessThan(CGRectGetMinY(memory2.frame), CGRectGetMinY(memory1024.frame),
        @"Memory must sort caller units by bytes, not lexicographic text.");

    [self revealRootGutterElement:filter];
    [filter tap];
    [self replaceFocusedText:@"caller-beta" existingLength:0];
    XCUIElement *beta = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label CONTAINS %@", @"caller-beta"]] firstMatch];
    NSDictionary *filtered = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return beta.exists && [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"name": @"processFilter", @"value": @"caller-beta" }];
    }];
    XCTAssertTrue(beta.exists);
    [self revealNativeTableElement:beta inTable:table];
    XCTAssertNil(filtered[@"values"][@"settings-input"]);
    XCTAssertEqualObjects([filtered[@"events"] lastObject][@"value"], (@{ @"name": @"processFilter", @"value": @"caller-beta" }));
    XCTAttachment *filterScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    filterScreen.name = @"process-list-filtered-caller-row";
    filterScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:filterScreen];
}

- (void)testMaximumTextFileExplorerModesKeepLongRawNamesReachableAndOpenable {
    if ([[self state][@"font_scale"] doubleValue] <= 3.0) {
        XCTSkip(@"Requires the largest accessibility content size; the dedicated maximum-text run sets and restores this preference.");
    }
    NSString *lastName = @"zz-last-raw-file-name-readable-at-max-text.bin";
    NSMutableArray<NSDictionary *> *entries = [NSMutableArray array];
    for (NSUInteger index = 0; index < 8; index++) {
        [entries addObject:@{
            @"name": [NSString stringWithFormat:@"entry-%02lu-caller-name.txt", (unsigned long)index],
            @"bytes": @1,
            @"size": @"1 B"
        }];
    }
    [entries addObject:@{ @"name": lastName, @"bytes": @1, @"size": @"1 B" }];

    for (NSString *mode in @[ @"list", @"icons", @"columns" ]) {
        NSData *data = [NSJSONSerialization dataWithJSONObject:@{
            @"fileView": mode,
            @"path": @"Home",
            @"directoryEntries": entries
        } options:0 error:nil];
        NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
        [self launchWithEnvironment:@{
            @"SDUI_VALIDATION_MODE": @"input-settings",
            @"SDUI_INPUT_TYPE": @"files/FileExplorer",
            @"SDUI_INPUT_PROPS": props
        }];
        XCTAssertEqualObjects([self state][@"error"], NSNull.null, @"%@ must accept the canonical FileExplorer props.", mode);
        XCTAssertGreaterThan([[self state][@"font_scale"] doubleValue], 3.0);
        XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
        XCUIElement *first = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", entries.firstObject[@"name"]]] firstMatch];
        XCUIElement *last = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", lastName]] firstMatch];
        XCTAssertTrue([first waitForExistenceWithTimeout:5], @"%@ must expose its supplied first raw filename.", mode);
        XCTAssertTrue([last waitForExistenceWithTimeout:5], @"%@ must expose its supplied final raw filename.", mode);
        XCTAttachment *beforeScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
        beforeScreen.name = [NSString stringWithFormat:@"file-explorer-%@-maximum-text-before-scroll", mode];
        beforeScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:beforeScreen];

        if ([mode isEqual:@"columns"]) {
            [self revealRootGutterElement:first];
            CGRect firstFrame = first.frame;
            CGFloat x = CGRectGetMidX(firstFrame);
            NSDictionary *visible = [self state];
            CGFloat rootTop = MAX([visible[@"scroll"][@"top"] doubleValue], CGRectGetMinY(self.app.frame));
            CGFloat rootBottom = MIN([visible[@"scroll"][@"top"] doubleValue] + [visible[@"scroll"][@"height"] doubleValue], [self visibleBottomForState:visible]);
            // The column begins at its first row. Keep both endpoints below that
            // boundary as well as inside the root-visible part of the column.
            CGFloat columnTop = MAX(rootTop + 12.0, CGRectGetMinY(firstFrame) + 12.0);
            CGFloat columnBottom = rootBottom - 12.0;
            CGFloat upperY = columnTop + 12.0;
            CGFloat lowerY = MIN(columnBottom - 12.0, upperY + 180.0);
            XCTAssertGreaterThan(lowerY - upperY, 48.0, @"Columns must expose a bounded inner-pan span.");
            XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
            NSDictionary *beforeInner = [self state];
            XCTAttachment *innerTree = [XCTAttachment attachmentWithString:self.app.debugDescription];
            innerTree.name = @"file-explorer-columns-maximum-text-before-inner-tree";
            innerTree.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:innerTree];
            XCTAttachment *innerGeometry = [XCTAttachment attachmentWithString:[NSString stringWithFormat:@"root=%@ first=%@ columnTop=%g columnBottom=%g start=(%g,%g) end=(%g,%g)", beforeInner[@"scroll"], NSStringFromCGRect(firstFrame), columnTop, columnBottom, x, lowerY, x, upperY]];
            innerGeometry.name = @"file-explorer-columns-maximum-text-before-inner-geometry";
            innerGeometry.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:innerGeometry];
            XCTAttachment *innerScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
            innerScreen.name = @"file-explorer-columns-maximum-text-before-inner-scroll";
            innerScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:innerScreen];
            for (NSUInteger attempt = 0; attempt < 6; attempt++) {
                [[origin coordinateWithOffset:CGVectorMake(x, lowerY)] pressForDuration:0.1
                                                    thenDragToCoordinate:[origin coordinateWithOffset:CGVectorMake(x, upperY)]];
            }
            NSDictionary *afterInner = [self state];
            innerTree = [XCTAttachment attachmentWithString:self.app.debugDescription];
            innerTree.name = @"file-explorer-columns-maximum-text-after-inner-tree";
            innerTree.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:innerTree];
            innerGeometry = [XCTAttachment attachmentWithString:[NSString stringWithFormat:@"root=%@ first=%@", afterInner[@"scroll"], NSStringFromCGRect(first.frame)]];
            innerGeometry.name = @"file-explorer-columns-maximum-text-after-inner-geometry";
            innerGeometry.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:innerGeometry];
            innerScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
            innerScreen.name = @"file-explorer-columns-maximum-text-after-inner-scroll";
            innerScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:innerScreen];
            XCTAssertEqualWithAccuracy([afterInner[@"scroll"][@"y"] doubleValue], [beforeInner[@"scroll"][@"y"] doubleValue], 1.0,
                @"Center-column drags must stay inside the nested Columns list.");

            // iOS must retain the inner scroll target even when the drag leaves
            // the visible column. This is distinct from the bounded inside pan.
            CGFloat outsideY = rootTop + 16.0;
            XCTAssertLessThan(outsideY, columnTop, @"The outside-pan endpoint must be above the visible Columns viewport.");
            NSDictionary *beforeOutside = [self state];
            innerTree = [XCTAttachment attachmentWithString:self.app.debugDescription];
            innerTree.name = @"file-explorer-columns-maximum-text-before-outside-pan-tree";
            innerTree.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:innerTree];
            innerGeometry = [XCTAttachment attachmentWithString:[NSString stringWithFormat:@"root=%@ cachedStart=(%g,%g) outsideEnd=(%g,%g) columnTop=%g", beforeOutside[@"scroll"], x, lowerY, x, outsideY, columnTop]];
            innerGeometry.name = @"file-explorer-columns-maximum-text-before-outside-pan-geometry";
            innerGeometry.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:innerGeometry];
            [[origin coordinateWithOffset:CGVectorMake(x, lowerY)] pressForDuration:0.1
                                                thenDragToCoordinate:[origin coordinateWithOffset:CGVectorMake(x, outsideY)]];
            NSDictionary *afterOutside = [self state];
            __block BOOL hasPriorY = NO;
            __block CGFloat priorY = 0.0;
            __block NSUInteger stableSamples = 0;
            NSDictionary *settledOutside = [self stateAfter:^BOOL(NSDictionary *candidate) {
                CGFloat y = [candidate[@"scroll"][@"y"] doubleValue];
                if (hasPriorY && ABS(y - priorY) <= 1.0) stableSamples += 1;
                else stableSamples = 0;
                priorY = y;
                hasPriorY = YES;
                return stableSamples >= 2;
            }];
            innerTree = [XCTAttachment attachmentWithString:self.app.debugDescription];
            innerTree.name = @"file-explorer-columns-maximum-text-after-outside-pan-tree";
            innerTree.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:innerTree];
            innerGeometry = [XCTAttachment attachmentWithString:[NSString stringWithFormat:@"before=%@ immediate=%@ settled=%@ stableSamples=%lu", beforeOutside[@"scroll"], afterOutside[@"scroll"], settledOutside[@"scroll"], (unsigned long)stableSamples]];
            innerGeometry.name = @"file-explorer-columns-maximum-text-after-outside-pan-settled-geometry";
            innerGeometry.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:innerGeometry];
            innerScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
            innerScreen.name = @"file-explorer-columns-maximum-text-after-outside-pan-settled";
            innerScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:innerScreen];
            XCTAssertGreaterThanOrEqual(stableSamples, 2U, @"The outside-pan momentum must settle before checking root ownership.");
            XCTAssertEqualWithAccuracy([settledOutside[@"scroll"][@"y"] doubleValue], [beforeOutside[@"scroll"][@"y"] doubleValue], 1.0,
                @"A Columns pan that ends outside its viewport must not retarget the root scroll.");
        }

        // Root scrolling must begin in the left gutter. A center pan belongs to Columns.
        [self revealRootGutterElement:last];
        XCTAssertTrue(last.isHittable, @"%@ must make its final raw filename reachable at maximum text size.", mode);
        CGRect frame = last.frame;
        NSDictionary *lastVisible = [self state];
        CGFloat lastTop = MAX([lastVisible[@"scroll"][@"top"] doubleValue], CGRectGetMinY(self.app.frame));
        CGFloat lastBottom = MIN([lastVisible[@"scroll"][@"top"] doubleValue] + [lastVisible[@"scroll"][@"height"] doubleValue], [self visibleBottomForState:lastVisible]);
        XCTAssertGreaterThan(CGRectGetWidth(frame), 0.0, @"%@ must paint the complete accessibility row.", mode);
        XCTAssertGreaterThan(CGRectGetHeight(frame), 0.0, @"%@ must keep a safe row target.", mode);
        XCTAssertTrue(CGRectIntersectsRect(frame, self.app.frame), @"%@ must keep the final row inside the app viewport.", mode);
        XCTAssertGreaterThanOrEqual(CGRectGetMidY(frame), lastTop, @"%@ must keep the raw filename center inside the root viewport.", mode);
        XCTAssertLessThanOrEqual(CGRectGetMidY(frame), lastBottom, @"%@ must keep the raw filename center inside the root viewport.", mode);

        [last tap];
        NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
            return [[candidate[@"events"] lastObject][@"event"] isEqual:@"ely:action"]
                && [[candidate[@"events"] lastObject][@"value"] isEqual:@{ @"action": @"select-file", @"path": lastName }];
        }];
        XCTAssertEqualObjects([selected[@"events"] lastObject][@"value"],
            (@{ @"action": @"select-file", @"path": lastName }));
        NSUInteger eventsBeforeOpen = [selected[@"events"] count];

        if ([mode isEqual:@"columns"]) {
            [last doubleTap];
        } else {
            XCUIElement *open = self.app.buttons[@"Open"];
            [self revealRootGutterElement:open];
            XCTAssertTrue(open.isHittable, @"%@ must expose its real Open control after selection.", mode);
            [open tap];
        }
        NSDictionary *opened = [self stateAfter:^BOOL(NSDictionary *candidate) {
            NSArray<NSDictionary *> *events = candidate[@"events"];
            if (events.count <= eventsBeforeOpen) return NO;
            NSUInteger openCount = 0;
            for (NSDictionary *event in [events subarrayWithRange:NSMakeRange(eventsBeforeOpen, events.count - eventsBeforeOpen)]) {
                NSDictionary *value = event[@"value"];
                if (![event[@"event"] isEqual:@"ely:action"]) return NO;
                if ([value isEqual:@{ @"action": @"open-file", @"path": lastName }]) openCount += 1;
                else if (![value isEqual:@{ @"action": @"select-file", @"path": lastName }]) return NO;
            }
            return openCount == 1;
        }];
        NSArray<NSDictionary *> *newOpenEvents = [opened[@"events"] subarrayWithRange:NSMakeRange(eventsBeforeOpen, [opened[@"events"] count] - eventsBeforeOpen)];
        NSUInteger rawOpenCount = 0;
        for (NSDictionary *event in newOpenEvents) {
            XCTAssertEqualObjects(event[@"event"], @"ely:action", @"Opening must not emit a legacy event.");
            if ([event[@"value"] isEqual:@{ @"action": @"open-file", @"path": lastName }]) rawOpenCount += 1;
            else XCTAssertEqualObjects(event[@"value"], (@{ @"action": @"select-file", @"path": lastName }),
                @"A double-tap may select the same file, but must not emit another action.");
        }
        XCTAssertEqual(rawOpenCount, 1U, @"%@ must emit exactly one raw open-file action.", mode);
        XCTAssertEqualObjects(newOpenEvents.lastObject[@"value"],
            (@{ @"action": @"open-file", @"path": lastName }));
        XCTAttachment *afterScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
        afterScreen.name = [NSString stringWithFormat:@"file-explorer-%@-maximum-text-after-open", mode];
        afterScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:afterScreen];
    }
}

- (void)testNativeRenderSurfaceLocalFieldReportsTheExactSourcePosition {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"rendering/RenderSurface",
        @"SDUI_INPUT_PROPS": @"{\"title\":\"Caller surface title\",\"description\":\"Caller surface description\",\"label\":\"Caller source image\",\"field\":true,\"position\":0.2,\"width\":240,\"ratio\":2}"
    }];
    XCUIElement *title = self.app.otherElements[@"Caller surface title"];
    XCTAssertTrue([title waitForExistenceWithTimeout:5]);
    XCTAssertTrue([self.app.staticTexts[@"Caller surface description"] waitForExistenceWithTimeout:5]);
    XCUIElement *canvas = self.app.images[@"Caller source image"];
    XCTAssertTrue([canvas waitForExistenceWithTimeout:5]);
    XCUIElement *slider = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Source position"]].firstMatch;
    XCTAssertTrue([slider waitForExistenceWithTimeout:5]);
    XCTAssertTrue(slider.isHittable);
    CGRect thumb = slider.frame;
    CGRect canvasFrame = canvas.frame;
    XCTAssertGreaterThan(canvasFrame.size.width, thumb.size.width);
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    CGFloat trackX = CGRectGetMinX(canvasFrame) + thumb.size.width * 0.5
        + (canvasFrame.size.width - thumb.size.width) * 0.75;
    [[origin coordinateWithOffset:CGVectorMake(trackX, CGRectGetMidY(thumb))] tap];
    NSDictionary *changed = [self stateAfter:^BOOL(NSDictionary *state) {
        NSDictionary *event = [state[@"events"] lastObject];
        return [event[@"event"] isEqual:@"change"] && [event[@"value"] isEqual:@{ @"position": @0.75 }];
    }];
    XCTAssertEqualObjects([changed[@"events"] lastObject][@"event"], @"change");
    XCTAssertEqualObjects([changed[@"events"] lastObject][@"value"], (@{ @"position": @0.75 }));
}

- (void)testNativeDisabledRenderSurfaceFieldKeepsTheSliderInert {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"rendering/RenderSurface",
        @"SDUI_INPUT_PROPS": @"{\"title\":\"Disabled surface title\",\"label\":\"Disabled source image\",\"field\":true,\"position\":0.2,\"disabled\":true}"
    }];
    XCUIElement *slider = [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Source position"]].firstMatch;
    XCTAssertTrue([slider waitForExistenceWithTimeout:5]);
    XCTAssertFalse(slider.enabled, @"A root-disabled RenderSurface must expose its source slider as disabled.");
    NSDictionary *before = [self state];
    CGRect frame = slider.frame;
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    [[origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(frame) + frame.size.width * 0.75, CGRectGetMidY(frame))] tap];
    NSDictionary *after = [self state];
    XCTAssertEqualObjects(after[@"values"], before[@"values"]);
    XCTAssertEqualObjects(after[@"events"], before[@"events"]);
}

- (void)testNativeRenderSurfaceHostReceivesThePhysicalRequestAndPublishesItsFrame {
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"rendering/RenderSurface",
        @"SDUI_SURFACE_HOST_TEST_MODE": @"valid",
        @"SDUI_INPUT_PROPS": @"{\"title\":\"Caller host title\",\"description\":\"Caller host description\",\"label\":\"Caller host image\",\"field\":false,\"action\":\"draw-caller\",\"revision\":\"caller-r1\",\"width\":240,\"ratio\":2}"
    }];
    NSDictionary *requested = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"surface_host_requests"] isKindOfClass:NSArray.class]
            && [state[@"surface_host_requests"] count] == 1;
    }];
    NSArray<NSDictionary *> *requests = requested[@"surface_host_requests"];
    XCTAssertEqual(requests.count, 1U);
    NSDictionary *request = requests.firstObject;
    XCTAssertEqualObjects(request[@"nodeId"], @"settings-input");
    XCTAssertEqualObjects(request[@"action"], @"draw-caller");
    XCTAssertEqualObjects(request[@"revision"], @"caller-r1");
    XCTAssertTrue([request[@"requestId"] isKindOfClass:NSNumber.class] && [request[@"requestId"] unsignedLongLongValue] > 0);
    XCUIElement *image = self.app.images[@"Caller host image"];
    XCTAssertTrue([image waitForExistenceWithTimeout:5]);
    CGFloat scale = UIScreen.mainScreen.scale;
    XCTAssertEqualWithAccuracy([request[@"width"] doubleValue], round(image.frame.size.width * scale), 1.0);
    XCTAssertEqualWithAccuracy([request[@"height"] doubleValue], round(image.frame.size.height * scale), 1.0);
    XCTAssertGreaterThan([request[@"width"] doubleValue], 0.);
    XCTAssertGreaterThan([request[@"height"] doubleValue], 0.);
    XCTAssertEqualWithAccuracy([request[@"width"] doubleValue] / [request[@"height"] doubleValue], 2., 0.05);
    XCUIElement *title = self.app.otherElements[@"Caller host title"];
    XCTAssertTrue([title waitForExistenceWithTimeout:5]);
    XCTAssertTrue([self.app.staticTexts[@"Caller host description"] waitForExistenceWithTimeout:5]);
    NSPredicate *pending = [NSPredicate predicateWithFormat:@"label CONTAINS[c] %@ OR label CONTAINS[c] %@", @"waiting", @"rendering"];
    XCUIElement *pendingStatus = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:pending].firstMatch;
    XCTNSPredicateExpectation *cleared = [[XCTNSPredicateExpectation alloc] initWithPredicate:[NSPredicate predicateWithFormat:@"exists == NO"] object:pendingStatus];
    XCTWaiterResult result = [[[XCTWaiter alloc] init] waitForExpectations:@[cleared] timeout:5];
    XCTAssertEqual(result, XCTWaiterResultCompleted,
        @"The host-frame arrival must clear the pending RenderSurface status.");
}

- (void)testNativeRenderSurfaceHostRejectsMalformedFramesWithoutChangingCallerValues {
    for (NSString *mode in @[ @"invalid-dimensions", @"invalid-pixels", @"failure" ]) {
        [self launchWithEnvironment:@{
            @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"rendering/RenderSurface",
            @"SDUI_SURFACE_HOST_TEST_MODE": mode,
            @"SDUI_INPUT_PROPS": @"{\"title\":\"Malformed host surface\",\"label\":\"Malformed host image\",\"field\":false,\"action\":\"draw-caller\",\"revision\":\"caller-r1\",\"width\":240,\"ratio\":2}"
        }];
        NSDictionary *before = [self state];
        NSDictionary *reported = [self stateAfter:^BOOL(NSDictionary *state) {
            return [state[@"surface_host_requests"] isKindOfClass:NSArray.class]
                && [state[@"surface_host_requests"] count] == 1;
        }];
        XCTAssertEqualObjects(reported[@"values"], before[@"values"]);
        NSArray<NSDictionary *> *events = reported[@"events"];
        XCTAssertLessThanOrEqual(events.count, 1U, @"%@ may emit only its initial host render action.", mode);
        for (NSDictionary *event in events) {
            XCTAssertFalse([event[@"event"] isEqual:@"change"] || [event[@"event"] isEqual:@"ely:change"],
                @"%@ malformed response must not emit a caller value change.", mode);
        }
        if (events.count == 1) {
            XCTAssertEqualObjects(events.firstObject[@"event"], @"ely:action");
            XCTAssertEqualObjects(events.firstObject[@"value"][@"action"], @"draw-caller");
        }
        NSPredicate *status = [NSPredicate predicateWithFormat:@"label CONTAINS[c] %@ OR label CONTAINS[c] %@ OR label CONTAINS[c] %@ OR label CONTAINS[c] %@", @"invalid", @"failed", @"failure", @"error"];
        XCUIElement *message = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:status].firstMatch;
        XCTAssertTrue([message waitForExistenceWithTimeout:5], @"%@ host response must expose an explicit RenderSurface failure status.", mode);
    }
}

- (void)testNativeFileExplorerAndFileListKeepCallerModifiedLabelsAndBlankMissingMetadata {
    NSArray<NSString *> *types = @[ @"files/FileExplorer", @"files/FileList" ];
    for (NSString *type in types) {
        NSDictionary *propsObject = @{
            @"fileView": @"list",
            @"path": @"Workspace",
            @"breadcrumbs": @[ @{ @"label": @"Workspace", @"value": @"workspace-raw" } ],
            @"directoryEntries": @[
                @{ @"name": @"caller-label.txt", @"value": @"caller-label-raw", @"size": @"Caller 4.8 KB", @"bytes": @4800, @"modified": @"Caller supplied timestamp", @"modifiedUnix": @99700 },
                @{ @"name": @"numeric-only.txt", @"value": @"numeric-only-raw", @"size": @"2 KB", @"bytes": @2048, @"modifiedUnix": @99800 },
                @{ @"name": @"missing-metadata.txt", @"value": @"missing-metadata-raw", @"size": @"3 KB", @"bytes": @3072 }
            ]
        };
        NSData *data = [NSJSONSerialization dataWithJSONObject:propsObject options:0 error:nil];
        NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
        [self launchWithEnvironment:@{ @"SDUI_DEBUG_A11Y": @"1", @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": type, @"SDUI_INPUT_PROPS": props }];
        XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
        for (NSString *name in @[ @"caller-label.txt", @"numeric-only.txt", @"missing-metadata.txt" ]) {
            XCUIElement *row = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", name]] firstMatch];
            XCTAssertTrue([row waitForExistenceWithTimeout:5], @"%@ must expose row %@.", type, name);
        }
        NSDictionary *observed = [self stateAfter:^BOOL(NSDictionary *candidate) {
            NSDictionary *debug = candidate[@"a11y_debug"];
            if (![debug isKindOfClass:NSDictionary.class]) return NO;
            NSDictionary *tree = debug[@"tree"];
            if (![tree isKindOfClass:NSDictionary.class]) return NO;
            NSDictionary *treeNodes = tree[@"nodes"];
            if (![treeNodes isKindOfClass:NSDictionary.class]) return NO;
            BOOL callerDate = NO;
            BOOL callerSize = NO;
            NSUInteger rows = 0;
            for (NSDictionary *node in treeNodes.allValues) {
                NSDictionary *aria = node[@"aria"];
                if (![aria[@"role"] isEqual:@"ListItem"]) continue;
                NSString *label = aria[@"label"];
                NSString *description = aria[@"description"];
                if (![label isKindOfClass:NSString.class]) continue;
                if ([label isEqual:@"caller-label.txt"] || [label isEqual:@"numeric-only.txt"] || [label isEqual:@"missing-metadata.txt"]) {
                    rows += 1;
                    callerDate = callerDate || ([label isEqual:@"caller-label.txt"] && [description containsString:@"Caller supplied timestamp"]);
                    callerSize = callerSize || ([label isEqual:@"caller-label.txt"] && [description containsString:@"Caller 4.8 KB"]);
                }
            }
            return [candidate[@"error"] isEqual:NSNull.null] && rows == 3 && callerDate && callerSize;
        }];
        NSDictionary *treeNodes = observed[@"a11y_debug"][@"tree"][@"nodes"];
        for (NSString *name in @[ @"caller-label.txt", @"numeric-only.txt", @"missing-metadata.txt" ]) {
            NSDictionary *row = nil;
            for (NSDictionary *node in treeNodes.allValues) {
                if ([node[@"aria"][@"role"] isEqual:@"ListItem"] && [node[@"aria"][@"label"] isEqual:name]) { row = node; break; }
            }
            XCTAssertNotNil(row, @"%@ must retain an accessibility row for %@.", type, name);
            NSString *description = row[@"aria"][@"description"];
            XCTAssertFalse([description containsString:@"years ago"],
                @"%@ must not invent a relative modified label for %@.", type, name);
        }
        XCUIElement *callerRow = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"caller-label.txt"]] firstMatch];
        XCTAssertGreaterThan(CGRectGetWidth(callerRow.frame), 0.0, @"%@ caller-sized row must have painted geometry.", type);
        XCTAssertGreaterThan(CGRectGetHeight(callerRow.frame), 0.0, @"%@ caller-sized row must have painted geometry.", type);
    }
}

- (void)testNativeGroupedListPreservesRowsAndEmitsRawActivationDetail {
    NSDictionary *propsObject = @{
        @"groups": @[
            @{ @"label": @"Pinned", @"items": @[
                @{ @"label": @"Ada", @"description": @"Primary contact", @"leading": @"A", @"trailing": @"Owner", @"value": @"raw-ada" }
            ] },
            @{ @"label": @"Recent", @"items": @[
                @{ @"label": @"Grace", @"description": @"Secondary contact", @"leading": @"G", @"trailing": @"Yesterday", @"value": @"raw-grace" }
            ] }
        ]
    };
    NSData *data = [NSJSONSerialization dataWithJSONObject:propsObject options:0 error:nil];
    NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{ @"SDUI_DEBUG_A11Y": @"1", @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"lists/GroupedList", @"SDUI_INPUT_PROPS": props }];
    XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *pinned = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Pinned"]] firstMatch];
    XCUIElement *recent = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Recent"]] firstMatch];
    XCTAssertTrue([pinned waitForExistenceWithTimeout:5]);
    XCTAssertTrue([recent waitForExistenceWithTimeout:5]);
    XCUIElement *ada = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Ada"]] firstMatch];
    XCTAssertTrue([ada waitForExistenceWithTimeout:5]);
    NSDictionary *a11y = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *debug = candidate[@"a11y_debug"];
        if (![debug isKindOfClass:NSDictionary.class]) return NO;
        NSDictionary *tree = debug[@"tree"];
        if (![tree isKindOfClass:NSDictionary.class]) return NO;
        NSDictionary *treeNodes = tree[@"nodes"];
        if (![treeNodes isKindOfClass:NSDictionary.class]) return NO;
        BOOL adaMetadata = NO;
        BOOL graceMetadata = NO;
        for (NSDictionary *node in treeNodes.allValues) {
            NSDictionary *aria = node[@"aria"];
            NSString *label = aria[@"label"];
            NSString *description = aria[@"description"];
            if ([label isEqual:@"Ada"]) {
                adaMetadata = [description containsString:@"Primary contact"] && [description containsString:@"Owner"];
            } else if ([label isEqual:@"Grace"]) {
                graceMetadata = [description containsString:@"Secondary contact"] && [description containsString:@"Yesterday"];
            }
        }
        return adaMetadata && graceMetadata;
    }];
    NSDictionary *treeNodes = a11y[@"a11y_debug"][@"tree"][@"nodes"];
    for (NSString *name in @[ @"Ada", @"Grace" ]) {
        NSDictionary *row = nil;
        for (NSDictionary *node in treeNodes.allValues) {
            if ([node[@"aria"][@"label"] isEqual:name]) { row = node; break; }
        }
        XCTAssertNotNil(row, @"The grouped list must preserve row %@ in the accessibility tree.", name);
    }
    [ada tap];
    NSDictionary *changed = [self stateAfter:^BOOL(NSDictionary *state) {
        NSDictionary *event = [state[@"events"] lastObject];
        return [event[@"event"] isEqual:@"change"]
            && [event[@"value"] isEqual:@{ @"action": @"activate-item", @"value": @"raw-ada" }];
    }];
    XCTAssertEqualObjects([changed[@"events"] lastObject][@"value"], (@{ @"action": @"activate-item", @"value": @"raw-ada" }));
}

- (void)testNativeSelectableListKeepsSettledSelectionAndIgnoresDisabledRows {
    NSDictionary *propsObject = @{
        @"items": @[
            @{ @"label": @"Alpha", @"value": @"raw-alpha", @"selected": @YES },
            @{ @"label": @"Beta", @"value": @"raw-beta" },
            @{ @"label": @"Locked", @"value": @"raw-locked", @"disabled": @YES }
        ]
    };
    NSData *data = [NSJSONSerialization dataWithJSONObject:propsObject options:0 error:nil];
    NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"lists/SelectableList", @"SDUI_INPUT_PROPS": props }];
    XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *alpha = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Alpha"]] firstMatch];
    XCUIElement *beta = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Beta"]] firstMatch];
    XCUIElement *locked = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Locked"]] firstMatch];
    XCTAssertTrue([alpha waitForExistenceWithTimeout:5]);
    XCTAssertTrue(alpha.selected, @"The caller-selected row must expose selected accessibility state.");
    XCTAssertTrue([beta waitForExistenceWithTimeout:5]);
    XCTAssertTrue([locked waitForExistenceWithTimeout:5]);
    XCTAssertFalse(locked.enabled);
    [beta tap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"values"][@"settings-input"] isEqual:@"raw-beta"];
    }];
    NSDictionary *change = [selected[@"events"] lastObject];
    XCTAssertEqualObjects(change[@"event"], @"change");
    XCTAssertEqualObjects(change[@"value"], (@{ @"value": @"raw-beta", @"values": @[ @"raw-beta" ] }));
    XCTAssertEqualObjects([self state][@"values"][@"settings-input"], @"raw-beta",
        @"The picked row must survive the renderer's settled rerender.");
    NSUInteger eventsBefore = [[self state][@"events"] count];
    [locked tap];
    NSDictionary *afterLockedTap = [self state];
    XCTAssertEqual([afterLockedTap[@"events"] count], eventsBefore);
    XCTAssertEqualObjects(afterLockedTap[@"values"][@"settings-input"], @"raw-beta");
}

- (void)testNativeOutlineShowsNumberLevelAndCurrentThenEmitsHeadingDetails {
    NSDictionary *propsObject = @{
        @"label": @"Document outline",
        @"items": @[
            @{ @"label": @"Introduction", @"number": @"1", @"level": @1, @"value": @"intro" },
            @{ @"label": @"Current section", @"number": @"2.1", @"level": @2, @"selected": @YES, @"value": @"current-raw" }
        ]
    };
    NSData *data = [NSJSONSerialization dataWithJSONObject:propsObject options:0 error:nil];
    NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"lists/Outline", @"SDUI_INPUT_PROPS": props }];
    XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *intro = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"1 Introduction"]] firstMatch];
    XCUIElement *current = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"2.1 Current section"]] firstMatch];
    XCTAssertTrue([intro waitForExistenceWithTimeout:5]);
    XCTAssertTrue([current waitForExistenceWithTimeout:5]);
    XCTAssertTrue(current.selected, @"The caller current heading must expose selected accessibility state.");
    // Visual indentation is checked in layout and pixel review; AX exposes the full row hit target.
    [intro tap];
    NSDictionary *reported = [self stateAfter:^BOOL(NSDictionary *state) {
        NSArray<NSDictionary *> *events = state[@"events"];
        if (events.count < 2) return NO;
        NSDictionary *change = events[events.count - 2];
        NSDictionary *action = events.lastObject;
        return [change[@"event"] isEqual:@"change"]
            && [change[@"value"] isEqual:@{ @"value": @"intro", @"values": @[ @"intro" ] }]
            && [action[@"event"] isEqual:@"ely:action"]
            && [action[@"value"] isEqual:@{ @"action": @"select-heading", @"headingId": @"intro" }];
    }];
    NSArray<NSDictionary *> *events = reported[@"events"];
    XCTAssertEqualObjects(events[events.count - 2][@"value"], (@{ @"value": @"intro", @"values": @[ @"intro" ] }));
    XCTAssertEqualObjects(events.lastObject[@"value"], (@{ @"action": @"select-heading", @"headingId": @"intro" }));
}

- (void)testNativeDirectoryListingReportsOpenSortCycleAndRawBreadcrumbValue {
    NSDictionary *propsObject = @{
        @"path": @[
            @{ @"label": @"Workspace", @"value": @"workspace-root", @"icon": @"⌂" },
            @{ @"label": @"Reports", @"value": @"reports-raw" }
        ],
        @"items": @[
            @{ @"label": @"report.txt", @"value": @"report-raw", @"icon": @"★", @"size": @"4 KB", @"modified": @"Caller date" },
            @{ @"label": @"archive.txt", @"value": @"archive-raw", @"size": @"2 KB", @"modified": @"Earlier date" }
        ]
    };
    NSData *data = [NSJSONSerialization dataWithJSONObject:propsObject options:0 error:nil];
    NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"lists/DirectoryListing", @"SDUI_INPUT_PROPS": props }];
    XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *report = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"report.txt"]] firstMatch];
    XCTAssertTrue([report waitForExistenceWithTimeout:5]);
    [report tap];
    NSDictionary *openedOnce = [self stateAfter:^BOOL(NSDictionary *state) {
        NSDictionary *event = [state[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:action"]
            && [event[@"value"] isEqual:@{ @"action": @"directory-open", @"value": @"report-raw", @"folder": @"report-raw" }];
    }];
    NSUInteger opensBeforeRepeat = [openedOnce[@"events"] count];
    [report tap];
    NSDictionary *openedTwice = [self stateAfter:^BOOL(NSDictionary *state) {
        return [state[@"events"] count] == opensBeforeRepeat + 1
            && [[state[@"events"] lastObject][@"value"] isEqual:@{ @"action": @"directory-open", @"value": @"report-raw", @"folder": @"report-raw" }];
    }];
    XCTAssertEqualObjects([openedTwice[@"events"] lastObject][@"value"],
        (@{ @"action": @"directory-open", @"value": @"report-raw", @"folder": @"report-raw" }));
    XCUIElement *modified = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Sort by Modified"]] firstMatch];
    XCTAssertTrue([modified waitForExistenceWithTimeout:5]);
    for (NSString *direction in @[ @"ascending", @"descending", @"none" ]) {
        [modified tap];
        NSDictionary *sorted = [self stateAfter:^BOOL(NSDictionary *state) {
            NSDictionary *event = [state[@"events"] lastObject];
            return [event[@"event"] isEqual:@"change"]
                && [event[@"value"] isEqual:@{ @"action": @"directory-sort", @"value": @"modified", @"direction": direction }];
        }];
        XCTAssertEqualObjects([sorted[@"events"] lastObject][@"value"],
            (@{ @"action": @"directory-sort", @"value": @"modified", @"direction": direction }));
    }
    XCUIElement *workspace = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"⌂ Workspace"]] firstMatch];
    XCTAssertTrue([workspace waitForExistenceWithTimeout:5]);
    [workspace tap];
    NSDictionary *climbed = [self stateAfter:^BOOL(NSDictionary *state) {
        NSDictionary *event = [state[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:action"]
            && [event[@"value"] isEqual:@{ @"action": @"directory-path", @"value": @"workspace-root" }];
    }];
    XCTAssertEqualObjects([climbed[@"events"] lastObject][@"value"],
        (@{ @"action": @"directory-path", @"value": @"workspace-root" }));
}


- (void)testMaximumTextTableColumnToolsAndHeaderActionsKeepReadableLayoutAndGeometry {
    if ([[self state][@"font_scale"] doubleValue] <= 3.0) {
        XCTSkip(@"Requires the largest accessibility content size; the dedicated maximum-text run sets and restores this preference.");
    }

    NSMutableArray<NSDictionary *> *rows = [NSMutableArray array];
    for (NSUInteger index = 0; index < 12; index++) {
        [rows addObject:@{
            @"id": [NSString stringWithFormat:@"owner-%02lu", (unsigned long)index],
            @"cells": @[
                [NSString stringWithFormat:@"Owner %02lu", (unsigned long)index],
                index % 2 == 0 ? @"Live" : @"Draft",
                index % 2 == 0 ? @"North" : @"South"
            ]
        }];
    }
    NSData *data = [NSJSONSerialization dataWithJSONObject:@{
        @"paged": @YES,
        @"pageSize": @8,
        @"columns": @[ @{ @"label": @"Owner" }, @{ @"label": @"Status" }, @{ @"label": @"Region" } ],
        @"rows": rows
    } options:0 error:nil];
    NSString *props = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    [self launchWithEnvironment:@{
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"tables/DataTable",
        @"SDUI_INPUT_PROPS": props
    }];
    XCTAssertGreaterThan([[self state][@"font_scale"] doubleValue], 3.0);

    void (^assertToolGeometry)(XCUIElement *, NSString *, BOOL) = ^(XCUIElement *tool, NSString *label, BOOL mustBeHittable) {
        XCTAssertTrue([tool waitForExistenceWithTimeout:5], @"%@ must be exposed at maximum text size.", label);
        [self revealRootGutterElement:tool];
        NSDictionary *state = [self state];
        CGRect frame = tool.frame;
        CGFloat top = MAX([state[@"scroll"][@"top"] doubleValue], CGRectGetMinY(self.app.frame));
        CGFloat bottom = MIN([state[@"scroll"][@"top"] doubleValue] + [state[@"scroll"][@"height"] doubleValue], [self visibleBottomForState:state]);
        if (mustBeHittable && tool.enabled) {
            XCTAssertTrue(tool.isHittable, @"%@ must accept a physical touch at maximum text size.", label);
        }
        XCTAssertGreaterThanOrEqual(CGRectGetMinX(frame), CGRectGetMinX(self.app.frame), @"%@ must not extend left of the phone viewport.", label);
        XCTAssertLessThanOrEqual(CGRectGetMaxX(frame), CGRectGetMaxX(self.app.frame), @"%@ must not extend right of the phone viewport.", label);
        XCTAssertGreaterThanOrEqual(CGRectGetMinY(frame), top, @"%@ must fit below the visible root top.", label);
        XCTAssertLessThanOrEqual(CGRectGetMaxY(frame), bottom, @"%@ must fit above the visible root bottom.", label);
        XCTAssertGreaterThanOrEqual(CGRectGetHeight(frame), 48.0, @"%@ must retain a touch-sized control.", label);
    };
    void (^tapToolKeepingRoot)(XCUIElement *, NSString *) = ^(XCUIElement *tool, NSString *label) {
        assertToolGeometry(tool, label, YES);
        XCTAssertTrue(tool.enabled, @"%@ must be enabled before its action is tested.", label);
        CGFloat beforeY = [[self state][@"scroll"][@"y"] doubleValue];
        [tool tap];
        CGFloat afterY = [[self state][@"scroll"][@"y"] doubleValue];
        XCTAssertEqualWithAccuracy(afterY, beforeY, 1.0, @"%@ must not move the root after its visible baseline is set.", label);
    };

    XCUIElement *adjust = self.app.buttons[@"Adjust columns"];
    assertToolGeometry(adjust, @"Adjust columns", YES);
    CGFloat openBeforeY = [[self state][@"scroll"][@"y"] doubleValue];
    [adjust tap];
    XCTAssertEqualWithAccuracy([[self state][@"scroll"][@"y"] doubleValue], openBeforeY, 1.0,
        @"Opening the native column panel must keep the root position.");

    NSArray<NSString *> *toolLabels = @[
        @"Adjust columns", @"Previous", @"Next", @"Move left", @"Move right", @"Narrower", @"Wider", @"Reset width"
    ];
    NSMutableDictionary<NSString *, XCUIElement *> *tools = [NSMutableDictionary dictionary];
    for (NSString *label in toolLabels) {
        XCUIElement *tool = self.app.buttons[label];
        tools[label] = tool;
        assertToolGeometry(tool, label, YES);
        XCTAttachment *toolScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
        toolScreen.name = [NSString stringWithFormat:@"maximum-text-table-column-tool-%@", [label stringByReplacingOccurrencesOfString:@" " withString:@"-"]];
        toolScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:toolScreen];
    }
    NSString *openTreeText = self.app.debugDescription;
    for (NSString *label in toolLabels) {
        XCTAssertNotEqual([openTreeText rangeOfString:label].location, NSNotFound,
            @"The open panel accessibility tree must name %@.", label);
    }
    XCTAttachment *openTree = [XCTAttachment attachmentWithString:openTreeText];
    openTree.name = @"maximum-text-table-column-tools-open-tree";
    openTree.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:openTree];
    XCTAttachment *openScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    openScreen.name = @"maximum-text-table-column-tools-open";
    openScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:openScreen];

    XCTAssertFalse(tools[@"Move left"].enabled, @"The first visible column cannot move left.");
    XCTAssertFalse(tools[@"Reset width"].enabled, @"A natural-width column cannot reset before it changes.");

    tapToolKeepingRoot(tools[@"Next"], @"Next");
    tapToolKeepingRoot(tools[@"Previous"], @"Previous");

    XCUIElementQuery *nodes = [self.app descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *table = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Data table"]] firstMatch];
    XCTAssertTrue([table waitForExistenceWithTimeout:5], @"The native Data table viewport must be exposed.");
    XCUIElementQuery *tableNodes = [table descendantsMatchingType:XCUIElementTypeAny];
    XCUIElement *ownerHeader = [[tableNodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner"]] firstMatch];
    XCUIElement *statusHeader = [[tableNodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Status"]] firstMatch];
    XCTAssertTrue([ownerHeader waitForExistenceWithTimeout:5], @"Owner must resolve inside the native table, not an SDK control.");
    XCTAssertTrue([statusHeader waitForExistenceWithTimeout:5], @"Status must resolve inside the native table, not an SDK control.");
    CGFloat ownerBeforeMove = CGRectGetMinX(ownerHeader.frame);
    CGFloat statusBeforeMove = CGRectGetMinX(statusHeader.frame);
    CGFloat statusWidthBeforeMove = CGRectGetWidth(statusHeader.frame);
    tapToolKeepingRoot(tools[@"Move right"], @"Move right");
    XCTAssertEqualWithAccuracy(CGRectGetMinX(statusHeader.frame), ownerBeforeMove, 1.0,
        @"Move right must place Status in Owner's former header slot.");
    XCTAssertEqualWithAccuracy(CGRectGetMinX(ownerHeader.frame), ownerBeforeMove + statusWidthBeforeMove, 1.0,
        @"Move right must place Owner after Status's original width.");
    XCTAssertGreaterThan(CGRectGetMinX(ownerHeader.frame), CGRectGetMinX(statusHeader.frame),
        @"Move right must place Owner after Status.");

    CGFloat naturalWidth = CGRectGetWidth(ownerHeader.frame);
    tapToolKeepingRoot(tools[@"Wider"], @"Wider");
    CGFloat widerWidth = CGRectGetWidth(ownerHeader.frame);
    XCTAssertGreaterThan(widerWidth, naturalWidth, @"Wider must increase the actual Owner header width.");
    tapToolKeepingRoot(tools[@"Narrower"], @"Narrower");
    CGFloat narrowerWidth = CGRectGetWidth(ownerHeader.frame);
    XCTAssertLessThan(narrowerWidth, widerWidth, @"Narrower must decrease the widened Owner header.");
    tapToolKeepingRoot(tools[@"Reset width"], @"Reset width");
    XCTAssertEqualWithAccuracy(CGRectGetWidth(ownerHeader.frame), naturalWidth, 1.0,
        @"Reset width must restore Owner's natural header width.");
    tapToolKeepingRoot(tools[@"Move left"], @"Move left");
    XCTAssertLessThan(CGRectGetMinX(ownerHeader.frame), CGRectGetMinX(statusHeader.frame),
        @"Move left must restore Owner before Status for the header sort gesture.");

    XCTAttachment *afterTree = [XCTAttachment attachmentWithString:self.app.debugDescription];
    afterTree.name = @"maximum-text-table-column-tools-after-actions-tree";
    afterTree.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:afterTree];
    XCTAttachment *afterScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    afterScreen.name = @"maximum-text-table-column-tools-after-actions";
    afterScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:afterScreen];

    assertToolGeometry(adjust, @"Adjust columns", YES);
    [adjust tap];
    XCUIElement *selectAll = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Select all rows"]] firstMatch];
    XCTAssertTrue([selectAll waitForExistenceWithTimeout:5]);
    [self revealRootGutterElement:selectAll];
    XCTAssertTrue(selectAll.isHittable, @"Select all rows must accept a physical touch.");
    CGFloat selectBeforeY = [[self state][@"scroll"][@"y"] doubleValue];
    [selectAll tap];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        NSDictionary *event = [candidate[@"events"] lastObject];
        return [event[@"event"] isEqual:@"ely:change"]
            && [event[@"value"] isEqual:@{ @"action": @"select-rows", @"count": @8 }];
    }];
    XCTAssertEqualWithAccuracy([selected[@"scroll"][@"y"] doubleValue], selectBeforeY, 1.0,
        @"Select all must not move the root after its visible baseline is set.");
    XCTAssertEqualObjects([selected[@"events"] lastObject][@"value"],
        (@{ @"action": @"select-rows", @"count": @8 }));

    NSDictionary *sortState = [self state];
    CGFloat sortTop = MAX([sortState[@"scroll"][@"top"] doubleValue], CGRectGetMinY(self.app.frame));
    CGFloat sortBottom = MIN([sortState[@"scroll"][@"top"] doubleValue] + [sortState[@"scroll"][@"height"] doubleValue], [self visibleBottomForState:sortState]);
    CGFloat sortLeft = MAX(CGRectGetMinX(table.frame), CGRectGetMinX(self.app.frame));
    CGFloat sortRight = MIN(CGRectGetMaxX(table.frame), CGRectGetMaxX(self.app.frame));
    CGRect sortViewport = CGRectMake(sortLeft, sortTop, sortRight - sortLeft, sortBottom - sortTop);
    CGRect sortableOwner = CGRectIntersection(ownerHeader.frame, sortViewport);
    XCTAssertGreaterThan(CGRectGetWidth(sortableOwner), 12.0, @"Owner must retain a visible horizontal tap span.");
    XCTAssertGreaterThan(CGRectGetHeight(sortableOwner), 12.0, @"Owner must retain a visible vertical tap span.");
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    XCUICoordinate *sortPoint = [origin coordinateWithOffset:CGVectorMake(CGRectGetMidX(sortableOwner), CGRectGetMidY(sortableOwner))];
    CGFloat sortBeforeY = [[self state][@"scroll"][@"y"] doubleValue];
    [sortPoint tap];
    XCTAssertEqualWithAccuracy([[self state][@"scroll"][@"y"] doubleValue], sortBeforeY, 1.0,
        @"The first Owner sort tap must not move the root.");
    [sortPoint tap];
    XCTAssertEqualWithAccuracy([[self state][@"scroll"][@"y"] doubleValue], sortBeforeY, 1.0,
        @"The second Owner sort tap must not move the root.");
    XCUIElement *owner11 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner: Owner 11"]] firstMatch];
    XCUIElement *owner10 = [[nodes matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Owner: Owner 10"]] firstMatch];
    NSDictionary *sorted = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return owner11.exists && owner10.exists
            && CGRectGetMinY(owner11.frame) < CGRectGetMinY(owner10.frame);
    }];
    XCTAssertNotNil(sorted, @"Descending Owner rows must settle after the second header tap.");
    XCTAssertLessThan(CGRectGetMinY(owner11.frame), CGRectGetMinY(owner10.frame),
        @"The second Owner header press must show natural-text descending order.");
    [self revealRootGutterElement:owner11];
    XCTAssertTrue(owner11.isHittable, @"The descending first row must become physically reachable.");
    [self revealRootGutterElement:owner10];
    XCTAssertTrue(owner10.isHittable, @"The next descending row must become physically reachable.");
}

- (void)testMaximumTextTableHorizontalDragKeepsRootPosition {
    if ([[self state][@"font_scale"] doubleValue] <= 3.0) {
        XCTSkip(@"Requires the largest accessibility content size; the dedicated maximum-text run sets and restores this preference.");
    }
    for (NSDictionary *sample in @[
        @{@"index":@82, @"first":@"Name", @"last":@"Status"},
        @{@"index":@1992, @"first":@"Owner", @"last":@"Quota"},
        @{@"index":@110, @"first":@"Name", @"last":@"Status"},
        @{@"index":@1210, @"first":@"Prompt", @"last":@"Tokens"},
        @{@"index":@1211, @"first":@"Prompt", @"last":@"Tokens"},
        @{@"index":@1845, @"first":@"Title", @"last":@"Due"},
        @{@"index":@1993, @"first":@"Owner", @"last":@"Quota"},
        @{@"index":@2009, @"first":@"Name", @"last":@"City"},
        @{@"index":@2015, @"first":@"Event", @"last":@"Value"},
        @{@"index":@2016, @"first":@"Event", @"last":@"Value"},
        @{@"index":@2025, @"first":@"PID", @"last":@"Memory"},
        @{@"index":@2026, @"first":@"PID", @"last":@"Memory"}
    ]) {
        NSNumber *index = sample[@"index"];
        [self launchWithEnvironment:@{@"SDUI_VALIDATION_MODE":@"catalogue-review", @"SDUI_FIXTURE_INDEX":index.stringValue}];
        NSDictionary *loaded = [self stateAfter:^BOOL(NSDictionary *state) { return [state[@"fixture_index"] isEqual:index]; }];
        XCTAssertGreaterThan([loaded[@"font_scale"] doubleValue],3.0);

        XCUIElementQuery *headers = [self.app descendantsMatchingType:XCUIElementTypeAny];
        XCUIElement *table = [[self.app descendantsMatchingType:XCUIElementTypeAny]
            matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Data table"]].firstMatch;
        XCUIElement *first = [[headers matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", sample[@"first"]]] firstMatch];
        XCUIElement *last = [[headers matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", sample[@"last"]]] firstMatch];
        XCTAssertTrue([table waitForExistenceWithTimeout:5], @"%@ must expose its actual Data table viewport.", index);
        XCTAssertTrue([first waitForExistenceWithTimeout:5], @"%@ must expose the first native table header.", sample[@"first"]);
        XCTAssertTrue([last waitForExistenceWithTimeout:5], @"%@ must expose the final native table header.", sample[@"last"]);

        // Vertical positioning begins in the root gutter so it cannot become a nested table pan.
        [self revealRootGutterElement:first];
        NSDictionary *positioned = [self state];
        CGFloat positionedTop = MAX([positioned[@"scroll"][@"top"] doubleValue], CGRectGetMinY(self.app.frame));
        CGFloat positionedBottom = MIN([positioned[@"scroll"][@"top"] doubleValue] + [positioned[@"scroll"][@"height"] doubleValue], [self visibleBottomForState:positioned]);
        XCTAssertGreaterThanOrEqual(CGRectGetMidY(first.frame), positionedTop, @"%@ must be vertically inside the root viewport before the horizontal drag.", sample[@"first"]);
        XCTAssertLessThanOrEqual(CGRectGetMidY(first.frame), positionedBottom, @"%@ must be vertically inside the root viewport before the horizontal drag.", sample[@"first"]);
        CGRect viewport = first.frame;
        CGRect tableViewport = table.frame;
        CGRect lastBefore = last.frame;
        NSDictionary *before = [self state];

        XCTAttachment *tree = [XCTAttachment attachmentWithString:self.app.debugDescription]; tree.name=[NSString stringWithFormat:@"table-%@-before-tree",index];tree.lifetime=XCTAttachmentLifetimeKeepAlways;[self addAttachment:tree];
        XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];screen.name=[NSString stringWithFormat:@"table-%@-before-horizontal-drag",index];screen.lifetime=XCTAttachmentLifetimeKeepAlways;[self addAttachment:screen];
        XCTAttachment *geometry = [XCTAttachment attachmentWithString:[NSString stringWithFormat:@"root=%@ table=%@ first=%@ last=%@", before[@"scroll"], NSStringFromCGRect(tableViewport), NSStringFromCGRect(viewport), NSStringFromCGRect(lastBefore)]];
        geometry.name=[NSString stringWithFormat:@"table-%@-root-geometry-before",index];geometry.lifetime=XCTAttachmentLifetimeKeepAlways;[self addAttachment:geometry];
        XCTAssertGreaterThan(CGRectGetWidth(viewport), 40.0, @"The real native table header must provide a horizontal gesture viewport.");
        CGFloat rootTop = [before[@"scroll"][@"top"] doubleValue];
        CGFloat rootBottom = MIN(rootTop + [before[@"scroll"][@"height"] doubleValue], [self visibleBottomForState:before]);
        CGFloat y = MIN(MAX(CGRectGetMidY(viewport), MAX(CGRectGetMinY(viewport), rootTop) + 12.0),
            MIN(CGRectGetMaxY(viewport), rootBottom) - 12.0);
        XCTAssertGreaterThanOrEqual(y, CGRectGetMinY(viewport));
        XCTAssertLessThanOrEqual(y, CGRectGetMaxY(viewport));
        XCTAssertGreaterThanOrEqual(y, rootTop);
        XCTAssertLessThanOrEqual(y, rootBottom);
        CGFloat tableLeft = MAX(CGRectGetMinX(tableViewport), CGRectGetMinX(self.app.frame));
        CGFloat tableRight = MIN(CGRectGetMaxX(tableViewport), CGRectGetMaxX(self.app.frame));
        XCTAssertGreaterThan(tableRight - tableLeft, 48.0, @"The actual Data table viewport must provide an inside horizontal gesture span.");
        XCUICoordinate *origin=[self.app coordinateWithNormalizedOffset:CGVectorMake(0,0)];
        XCUICoordinate *start=[origin coordinateWithOffset:CGVectorMake(tableRight - 12.0,y)];
        XCUICoordinate *end=[origin coordinateWithOffset:CGVectorMake(tableLeft + 12.0,y)];
        XCUIElement *trend = [[headers matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Trend"]] firstMatch];
        BOOL capturedTrend = NO;
        for (NSUInteger attempt=0;attempt<12;attempt++) {
            [start pressForDuration:0.1 thenDragToCoordinate:end];
            if ([index isEqual:@1992] && !capturedTrend && trend.isHittable) {
                XCTAssertTrue(CGRectIntersectsRect(trend.frame, tableViewport), @"Trend must be inside the real Data table viewport before Quota is revealed.");
                XCTAttachment *trendScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
                trendScreen.name = @"table-1992-mid-trend-inside-view";
                trendScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
                [self addAttachment:trendScreen];
                capturedTrend = YES;
            }
        }
        if ([index isEqual:@1992]) XCTAssertTrue(capturedTrend, @"Trend must become reachable before the final Quota header.");
        NSDictionary *after=[self state];
        screen=[XCTAttachment attachmentWithScreenshot:self.app.screenshot];screen.name=[NSString stringWithFormat:@"table-%@-after-horizontal-drag-last-column-proof",index];screen.lifetime=XCTAttachmentLifetimeKeepAlways;[self addAttachment:screen];
        tree=[XCTAttachment attachmentWithString:self.app.debugDescription];tree.name=[NSString stringWithFormat:@"table-%@-after-tree",index];tree.lifetime=XCTAttachmentLifetimeKeepAlways;[self addAttachment:tree];
        geometry=[XCTAttachment attachmentWithString:[NSString stringWithFormat:@"root=%@ table=%@ first=%@ last=%@", after[@"scroll"], NSStringFromCGRect(table.frame), NSStringFromCGRect(first.frame), NSStringFromCGRect(last.frame)]];
        geometry.name=[NSString stringWithFormat:@"table-%@-root-geometry-after",index];geometry.lifetime=XCTAttachmentLifetimeKeepAlways;[self addAttachment:geometry];

        XCTAssertEqualWithAccuracy([after[@"scroll"][@"y"] doubleValue],[before[@"scroll"][@"y"] doubleValue],1.0);
        XCTAssertTrue(last.isHittable, @"%@ must become reachable after the inside-table horizontal pan.", sample[@"last"]);
        BOOL lastInitiallyVisible = CGRectGetMinX(lastBefore) >= tableLeft - 0.5
            && CGRectGetMaxX(lastBefore) <= tableRight + 0.5;
        if (lastInitiallyVisible) {
            XCTAssertEqualWithAccuracy(CGRectGetMinX(last.frame), CGRectGetMinX(lastBefore), 1.0,
                @"%@ must stay in place when the final column already fits the viewport.", sample[@"last"]);
        } else {
            XCTAssertLessThan(CGRectGetMinX(last.frame), CGRectGetMinX(lastBefore),
                @"%@ must move left into the table viewport after the horizontal pan.", sample[@"last"]);
        }
    }
}

- (void)testNativeCallerMetadataInputsAndCheckpointRewindPreserveProvidedValues {
    // TagInput: the caller label names the input and the initial tags stay removable.
    NSData *tags = [NSJSONSerialization dataWithJSONObject:@{ @"label": @"Caller tags", @"placeholder": @"Add caller tag", @"value": @"alpha,beta" } options:0 error:nil];
    XCTAssertNotNil(tags);
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"forms/TagInput", @"SDUI_INPUT_PROPS": [[NSString alloc] initWithData:tags encoding:NSUTF8StringEncoding] }];
    XCTAssertEqualObjects([self state][@"error"], NSNull.null);
    XCUIElement *tagField = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Caller tags"]].firstMatch;
    XCTAssertTrue([tagField waitForExistenceWithTimeout:5], @"the caller label names the tag input");
    for (NSString *chip in @[ @"Remove alpha", @"Remove beta" ]) {
        XCTAssertTrue([self.app.buttons[chip] waitForExistenceWithTimeout:5], @"initial tag %@ stays removable", chip);
    }
    XCTAttachment *tagsScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    tagsScreen.name = @"caller-tag-input";
    tagsScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:tagsScreen];

    // A disabled tag input keeps its label but accepts no edits.
    NSData *disabledTags = [NSJSONSerialization dataWithJSONObject:@{ @"label": @"Caller tags", @"placeholder": @"Add caller tag", @"value": @"rust", @"disabled": @YES } options:0 error:nil];
    XCTAssertNotNil(disabledTags);
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"forms/TagInput", @"SDUI_INPUT_PROPS": [[NSString alloc] initWithData:disabledTags encoding:NSUTF8StringEncoding] }];
    XCTAssertEqualObjects([self state][@"error"], NSNull.null);
    XCUIElement *disabledField = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Caller tags"]].firstMatch;
    XCTAssertTrue([disabledField waitForExistenceWithTimeout:5]);
    XCTAssertFalse(disabledField.enabled, @"the disabled caller tag input stays inert");

    // EventLogger: caller label, value and disabled state reach the real input.
    NSData *logger = [NSJSONSerialization dataWithJSONObject:@{ @"content": @"Caller watches this box", @"label": @"Caller event field", @"value": @"caller initial", @"placeholder": @"Caller placeholder", @"disabled": @YES } options:0 error:nil];
    XCTAssertNotNil(logger);
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"tooling/EventLogger", @"SDUI_INPUT_PROPS": [[NSString alloc] initWithData:logger encoding:NSUTF8StringEncoding] }];
    XCTAssertEqualObjects([self state][@"error"], NSNull.null);
    XCUIElement *loggerField = [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Caller event field"]].firstMatch;
    XCTAssertTrue([loggerField waitForExistenceWithTimeout:5], @"the caller label names the event input");
    XCTAssertEqualObjects(loggerField.value, @"caller initial");
    XCTAssertFalse(loggerField.enabled, @"the disabled caller event input stays inert");
    XCTAttachment *loggerScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    loggerScreen.name = @"caller-event-logger";
    loggerScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:loggerScreen];

    // CheckpointList: every rewind control dispatches the raw caller key.
    NSData *checkpoints = [NSJSONSerialization dataWithJSONObject:@{ @"items": NSNull.null, @"checkpoints": @[
        @{ @"value": @"checkpoint:fixed", @"label": @"Fixed", @"time": @"2m ago", @"files": @3, @"current": @YES },
        @{ @"value": @"checkpoint:tests", @"label": @"Ran tests", @"time": @"9m ago", @"files": @2 },
        @{ @"value": @"checkpoint:contrast/β", @"label": @"Measured contrast", @"time": @"32m ago", @"files": @0 }
    ] } options:0 error:nil];
    XCTAssertNotNil(checkpoints);
    [self launchWithEnvironment:@{ @"SDUI_VALIDATION_MODE": @"input-settings", @"SDUI_INPUT_TYPE": @"agent/CheckpointList", @"SDUI_INPUT_PROPS": [[NSString alloc] initWithData:checkpoints encoding:NSUTF8StringEncoding] }];
    XCTAssertEqualObjects([self state][@"error"], NSNull.null);
    NSArray<XCUIElement *> *rewinds = [self.app.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Rewind to here"]].allElementsBoundByIndex;
    XCTAssertEqual(rewinds.count, 2U, @"only the non-current checkpoints offer a rewind");
    XCTAttachment *checkpointScreen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
    checkpointScreen.name = @"caller-checkpoints";
    checkpointScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:checkpointScreen];
    [rewinds.firstObject tap];
    NSDictionary *rewound = [self stateAfter:^BOOL(NSDictionary *candidate) {
        for (NSDictionary *event in candidate[@"events"]) {
            if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isKindOfClass:NSDictionary.class]
                && [event[@"value"][@"rewind"] isKindOfClass:NSString.class]) return YES;
        }
        return NO;
    }];
    NSSet<NSString *> *rawKeys = [NSSet setWithArray:@[@"checkpoint:fixed", @"checkpoint:tests", @"checkpoint:contrast/β"]];
    NSUInteger matches = 0;
    for (NSDictionary *event in rewound[@"events"]) {
        if ([event[@"event"] isEqual:@"ely:action"] && [event[@"value"] isKindOfClass:NSDictionary.class]
            && [rawKeys containsObject:event[@"value"][@"rewind"]]) matches++;
    }
    XCTAssertEqual(matches, 1U, @"rewind dispatches one raw caller key, never a synthetic index");
}

// The rapid runner provisions the batch in the simulator data container.
- (NSString *)nativeJSON:(id)object {
    NSData *data = [NSJSONSerialization dataWithJSONObject:object options:0 error:nil];
    XCTAssertNotNil(data);
    return [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
}

- (CGRect)fixtureRect:(NSDictionary *)state {
    NSDictionary *b = state[@"bounds"][@"fixture"];
    XCTAssertTrue([b isKindOfClass:NSDictionary.class]);
    return CGRectMake([b[@"x"] doubleValue], [b[@"y"] doubleValue],
        [b[@"width"] doubleValue], [b[@"height"] doubleValue]);
}

- (NSDictionary *)launchNativeCase:(NSString *)name props:(NSDictionary *)props {
    return [self launchNativeCase:name props:props children:nil];
}

- (NSDictionary *)launchNativeCase:(NSString *)name props:(NSDictionary *)props children:(NSArray *)children {
    NSMutableDictionary *env = [@{
        @"SDUI_VALIDATION_MODE": @"catalogue-review",
        @"SDUI_NATIVE_CASES": @"1",
        @"SDUI_FIXTURE_NAME": name,
        @"SDUI_REDUCED_MOTION": @"1"
    } mutableCopy];
    if (props) env[@"SDUI_FIXTURE_PROPS"] = [self nativeJSON:props];
    if (children) env[@"SDUI_FIXTURE_CHILDREN"] = [self nativeJSON:children];
    [self launchWithEnvironment:env];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *s) {
        return [s[@"fixture_name"] isEqual:name] &&
            [s[@"bounds"][@"fixture"][@"width"] doubleValue] > 0 &&
            [s[@"bounds"][@"fixture"][@"height"] doubleValue] > 0;
    }];
    XCTAssertEqualObjects(state[@"fixture_name"], name);
    XCTAssertTrue(!state[@"error"] || [state[@"error"] isKindOfClass:NSNull.class],
        @"%@ rendered an error: %@", name, state[@"error"]);
    XCTAssertTrue(!state[@"review_error"] || [state[@"review_error"] isKindOfClass:NSNull.class],
        @"%@ had a review error: %@", name, state[@"review_error"]);
    return state;
}

- (NSUInteger)changedPixelsInRect:(CGRect)rect
                             first:(XCUIScreenshot *)first
                            second:(XCUIScreenshot *)second {
    CGImageRef a = first.image.CGImage;
    CGImageRef b = second.image.CGImage;
    if (CGImageGetWidth(a) != CGImageGetWidth(b) || CGImageGetHeight(a) != CGImageGetHeight(b)) {
        return NSUIntegerMax;
    }
    CGFloat sx = CGImageGetWidth(a) / CGRectGetWidth(self.app.frame);
    CGFloat sy = CGImageGetHeight(a) / CGRectGetHeight(self.app.frame);
    CGRect pixels = CGRectIntegral(CGRectApplyAffineTransform(rect, CGAffineTransformMakeScale(sx, sy)));
    pixels = CGRectIntersection(pixels, CGRectMake(0, 0, CGImageGetWidth(a), CGImageGetHeight(a)));
    XCTAssertFalse(CGRectIsEmpty(pixels));
    NSData *left = [self rgbaForScreenshot:first];
    NSData *right = [self rgbaForScreenshot:second];
    const uint8_t *lp = left.bytes, *rp = right.bytes;
    size_t width = CGImageGetWidth(a);
    NSUInteger changed = 0;
    for (NSUInteger y = CGRectGetMinY(pixels); y < CGRectGetMaxY(pixels); y++) {
        for (NSUInteger x = CGRectGetMinX(pixels); x < CGRectGetMaxX(pixels); x++) {
            size_t offset = (y * width + x) * 4;
            NSUInteger delta = ABS((int)lp[offset] - (int)rp[offset])
                + ABS((int)lp[offset + 1] - (int)rp[offset + 1])
                + ABS((int)lp[offset + 2] - (int)rp[offset + 2]);
            if (delta > 24) changed++;
        }
    }
    return changed;
}

- (void)pump:(NSTimeInterval)seconds {
    [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:seconds]];
}

- (void)tapFixturePointInState:(NSDictionary *)state x:(CGFloat)x y:(CGFloat)y {
    CGRect b = [self fixtureRect:state];
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    [[origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(b) + x, CGRectGetMinY(b) + y)] tap];
}

- (void)dragFixtureFromX:(CGFloat)x1 y:(CGFloat)y1 toX:(CGFloat)x2 y:(CGFloat)y2 state:(NSDictionary *)state {
    CGRect b = [self fixtureRect:state];
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    XCUICoordinate *start = [origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(b) + x1, CGRectGetMinY(b) + y1)];
    XCUICoordinate *end = [origin coordinateWithOffset:CGVectorMake(CGRectGetMinX(b) + x2, CGRectGetMinY(b) + y2)];
    [start pressForDuration:0.1 thenDragToCoordinate:end];
}

- (void)testNativeDetailInteractions {
    XCTSkipUnless([NSProcessInfo.processInfo.environment[@"SDUI_NATIVE_CASES"] boolValue],
                  @"Requires the native fixture batch");

    // A long-press-only trigger is inert on a short touch.
    NSDictionary *touch = [self launchNativeCase:@"interaction/TouchMenu" props:nil];
    [self tapFixturePointInState:touch x:24 y:24];
    [self pump:0.35];
    XCTAssertEqual([[self state][@"events"] count], 0U, @"short touch must not open a long-press menu");

    // Disabling long press makes a normal touch open the same native menu.
    NSArray *touchItems = @[
        @{@"value": @"open", @"label": @"Open"},
        @{@"value": @"close", @"label": @"Close"}
    ];
    touch = [self launchNativeCase:@"interaction/TouchMenu"
        props:@{@"longPress": @NO, @"items": touchItems}];
    [self tapFixturePointInState:touch x:24 y:24];
    XCUIElement *open = [self firstHittable:[[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Open"]]];
    XCUIElement *close = [self firstHittable:[[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Close"]]];
    XCTAssertNotNil(open, @"short-touch mode must expose the first menu item");
    XCTAssertNotNil(close, @"the menu must expose every item in order");
    [close tap];
    NSDictionary *openState = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    XCTAssertEqualObjects([openState[@"events"] lastObject][@"event"], @"ely:action");
    XCTAssertEqualObjects([openState[@"events"] lastObject][@"value"], @"close");

    // Busy dialogs keep every action inert on both compact and wide layouts.
    NSDictionary *busy = [self launchNativeCase:@"overlays/DeleteMessageDialog" props:@{@"busy": @YES}];
    CGRect busyBounds = [self fixtureRect:busy];
    (void)busyBounds;
    BOOL narrow = CGRectGetWidth(self.app.frame) < 480;
    CGFloat midX = CGRectGetMidX(self.app.frame), midY = CGRectGetMidY(self.app.frame);
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    for (NSInteger action = 0; action < 3; action++) {
        CGFloat x = midX + (narrow ? 0 : (action - 1) * 115);
        CGFloat y = midY + (narrow ? 1 + action * 56 : 58);
        [[origin coordinateWithOffset:CGVectorMake(x, y)] tap];
        [self pump:0.2];
    }
    XCTAssertEqual([[self state][@"events"] count], 0U, @"busy delete dialog actions must not fire");

    // Tapping a timed word seeks the transcript to its start.
    NSDictionary *transcript = [self launchNativeCase:@"media/TranscriptView" props:nil];
    CGRect transcriptBounds = [self fixtureRect:transcript];
    [self tapFixturePointInState:transcript
        x:CGRectGetWidth(transcriptBounds) - 54.0 y:105.0];
    NSDictionary *sought = [self stateAfter:^BOOL(NSDictionary *s) {
        return [s[@"events"] count] > 0 && [s[@"values"][@"fixture"] isKindOfClass:NSNumber.class];
    }];
    XCTAssertEqualObjects([sought[@"events"] lastObject][@"event"], @"change");
    XCTAssertEqualObjects([sought[@"events"] lastObject][@"value"], @1000);
    XCTAssertEqualObjects(sought[@"values"][@"fixture"], @1000);

    // A second toggle emits the opposite boolean and keeps the full flag map.
    NSDictionary *flags = [self launchNativeCase:@"settings/FeatureFlags" props:nil];
    [self tapFixturePointInState:flags x:73 y:132];
    NSDictionary *firstToggle = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] >= 1; }];
    XCTAssertEqualObjects([firstToggle[@"events"] lastObject][@"value"], @{@"new-nav": @NO});
    [self tapFixturePointInState:firstToggle x:73 y:132];
    NSDictionary *secondToggle = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] >= 2; }];
    XCTAssertEqualObjects([secondToggle[@"events"] lastObject][@"value"], @{@"new-nav": @YES});

    // The horizontal orientation changes layout and selects its first item.
    NSDictionary *vertical = [self launchNativeCase:@"interaction/RovingFocus" props:nil];
    NSDictionary *horizontal = [self launchNativeCase:@"interaction/RovingFocus" props:@{@"vertical": @NO}];
    XCTAssertLessThan(CGRectGetHeight([self fixtureRect:horizontal]), CGRectGetHeight([self fixtureRect:vertical]));
    [self tapFixturePointInState:horizontal x:16 y:12];
    NSDictionary *focused = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    XCTAssertEqualObjects([focused[@"events"] lastObject][@"value"], @"one");

    // The sell side of the ladder emits the ask price and side.
    NSDictionary *ladder = [self launchNativeCase:@"finance/DomLadder" props:nil];
    CGRect lb = [self fixtureRect:ladder];
    [self tapFixturePointInState:ladder x:CGRectGetWidth(lb) * 0.85 y:189];
    NSDictionary *sold = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    XCTAssertEqualObjects([sold[@"events"] lastObject][@"event"], @"ely:action");
    XCTAssertEqualObjects([sold[@"events"] lastObject][@"value"],
        (@{@"action": @"trade", @"side": @"sell", @"price": @10.25}));

}

- (void)testNativeCanvasTools {
    XCTSkipUnless([NSProcessInfo.processInfo.environment[@"SDUI_NATIVE_CASES"] boolValue],
                  @"Requires the native fixture batch");

    // The selected shape emits its key as a change.
    NSDictionary *canvas = [self launchNativeCase:@"canvas/ToolLayer" props:@{@"tool": @"select"}];
    [self tapFixturePointInState:canvas x:100 y:80];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    XCTAssertEqualObjects([selected[@"events"] lastObject][@"event"], @"change");
    XCTAssertEqualObjects([selected[@"events"] lastObject][@"value"], @[@"rect-1"]);
    XCTAssertEqualObjects(selected[@"values"][@"fixture"], @[@"rect-1"]);

    // Selecting and dragging a shape moves it by the drag delta.
    [self dragFixtureFromX:100 y:80 toX:170 y:125 state:selected];
    NSDictionary *moved = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] >= 2; }];
    NSDictionary *move = [moved[@"events"] lastObject][@"value"];
    XCTAssertEqualObjects(move[@"action"], @"move");
    XCTAssertEqualObjects(move[@"keys"], @[@"rect-1"]);
    XCTAssertEqualWithAccuracy([move[@"dx"] doubleValue], 70.0, 4.0);
    XCTAssertEqualWithAccuracy([move[@"dy"] doubleValue], 45.0, 4.0);

    // Dragging the selected bottom-right handle emits a resize frame.
    NSDictionary *resizeReady = [self launchNativeCase:@"canvas/ToolLayer" props:@{@"tool": @"select"}];
    [self tapFixturePointInState:resizeReady x:100 y:80];
    NSDictionary *resizeSelected = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    [self dragFixtureFromX:155 y:113 toX:180 y:133 state:resizeSelected];
    NSDictionary *resized = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] >= 2; }];
    NSDictionary *resize = [resized[@"events"] lastObject][@"value"];
    XCTAssertEqualObjects(resize[@"action"], @"resize");
    XCTAssertEqualObjects(resize[@"key"], @"rect-1");
    XCTAssertGreaterThan([resize[@"frame"][@"width"] doubleValue], 110.0);
    XCTAssertGreaterThan([resize[@"frame"][@"height"] doubleValue], 68.0);

    // Ellipse, pen, text and note tools produce their own draw payloads.
    NSDictionary *ellipseCase = [self launchNativeCase:@"canvas/ToolLayer" props:@{@"tool": @"ellipse"}];
    [self dragFixtureFromX:170 y:60 toX:240 y:120 state:ellipseCase];
    NSDictionary *ellipse = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    XCTAssertEqualObjects([ellipse[@"events"] lastObject][@"value"][@"action"], @"draw");
    XCTAssertEqualObjects([ellipse[@"events"] lastObject][@"value"][@"shape"], @"ellipse");

    NSDictionary *penCase = [self launchNativeCase:@"canvas/ToolLayer" props:@{@"tool": @"pen"}];
    [self dragFixtureFromX:150 y:80 toX:260 y:160 state:penCase];
    NSDictionary *pen = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    NSDictionary *stroke = [pen[@"events"] lastObject][@"value"][@"shape"];
    XCTAssertEqualObjects([pen[@"events"] lastObject][@"value"][@"action"], @"draw");
    XCTAssertTrue([stroke[@"points"] isKindOfClass:NSArray.class]);
    XCTAssertGreaterThanOrEqual([stroke[@"points"] count], 2U);
    XCTAssertTrue([stroke[@"width"] isKindOfClass:NSNumber.class]);

    NSDictionary *textCase = [self launchNativeCase:@"canvas/ToolLayer" props:@{@"tool": @"text"}];
    [self tapFixturePointInState:textCase x:200 y:120];
    NSDictionary *text = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    XCTAssertEqualObjects([text[@"events"] lastObject][@"value"][@"action"], @"draw");
    XCTAssertEqualObjects([text[@"events"] lastObject][@"value"][@"shape"][@"text"], @"Text");

    NSDictionary *noteCase = [self launchNativeCase:@"canvas/ToolLayer" props:@{@"tool": @"note"}];
    [self tapFixturePointInState:noteCase x:200 y:120];
    NSDictionary *note = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    XCTAssertEqualObjects([note[@"events"] lastObject][@"value"][@"action"], @"draw");
    XCTAssertEqualObjects([note[@"events"] lastObject][@"value"][@"shape"][@"note"], @"Note");

    // A connector between two shapes emits both endpoints.
    NSArray *twoShapes = @[
        @{@"key": @"a", @"name": @"First", @"kind": @"rect", @"x": @40, @"y": @40, @"width": @80, @"height": @60},
        @{@"key": @"b", @"name": @"Second", @"kind": @"rect", @"x": @220, @"y": @120, @"width": @80, @"height": @60}
    ];
    NSDictionary *connectorCase = [self launchNativeCase:@"canvas/ToolLayer"
        props:@{@"tool": @"connector", @"shapes": twoShapes}];
    [self dragFixtureFromX:80 y:70 toX:260 y:150 state:connectorCase];
    NSDictionary *linked = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    XCTAssertEqualObjects([linked[@"events"] lastObject][@"value"][@"action"], @"link");
    XCTAssertEqualObjects([linked[@"events"] lastObject][@"value"][@"from"], @"a");
    XCTAssertEqualObjects([linked[@"events"] lastObject][@"value"][@"to"], @"b");

    // Zooming the canvas scales the drawn frame's canvas coordinates.
    NSDictionary *zoomOne = [self launchNativeCase:@"canvas/ToolLayer"
        props:@{@"tool": @"rect", @"zoom": @1}];
    [self dragFixtureFromX:210 y:52 toX:270 y:108 state:zoomOne];
    NSDictionary *z1 = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    double zoomWidthOne = [[z1[@"events"] lastObject][@"value"][@"frame"][@"width"] doubleValue];
    NSDictionary *zoomTwo = [self launchNativeCase:@"canvas/ToolLayer"
        props:@{@"tool": @"rect", @"zoom": @2}];
    [self dragFixtureFromX:210 y:52 toX:270 y:108 state:zoomTwo];
    NSDictionary *z2 = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    double zoomWidthTwo = [[z2[@"events"] lastObject][@"value"][@"frame"][@"width"] doubleValue];
    XCTAssertGreaterThan(zoomWidthOne, 0.0);
    XCTAssertGreaterThan(zoomWidthTwo, 0.0);
    XCTAssertEqualWithAccuracy(zoomWidthOne / zoomWidthTwo, 2.0, 0.15);
}

- (void)testNativeRaisedPriorityOrdersOverlappingLayers {
    XCTSkipUnless([NSProcessInfo.processInfo.environment[@"SDUI_NATIVE_CASES"] boolValue],
                  @"Requires the native fixture batch");
    NSDictionary *low = @{@"id": @"low", @"type": @"primitives/Raised", @"props": @{@"priority": @0},
        @"children": @[@{@"id": @"low-label", @"type": @"basic/button", @"props": @{@"label": @"LOW"}}]};
    NSDictionary *high = @{@"id": @"high", @"type": @"primitives/Raised", @"props": @{@"priority": @20},
        @"children": @[@{@"id": @"high-label", @"type": @"basic/button", @"props": @{@"label": @"HIGH"}}]};
    NSArray *sizer = @[@{@"id": @"sizer", @"type": @"text", @"props": @{@"text": @"Layering sample"}}];
    NSDictionary *first = [self launchNativeCase:@"primitives/Raised" props:@{@"priority": @0}
        children:[sizer arrayByAddingObjectsFromArray:@[low, high]]];
    [self pump:0.3];
    XCUIScreenshot *firstShot = self.app.screenshot;
    // Swap priorities while preserving child order and geometry.
    NSMutableDictionary *swappedLow = [low mutableCopy];
    NSMutableDictionary *swappedHigh = [high mutableCopy];
    swappedLow[@"props"] = @{@"priority": @20};
    swappedHigh[@"props"] = @{@"priority": @0};
    NSDictionary *second = [self launchNativeCase:@"primitives/Raised" props:@{@"priority": @0}
        children:[sizer arrayByAddingObjectsFromArray:@[swappedLow, swappedHigh]]];
    [self pump:0.3];
    XCUIScreenshot *secondShot = self.app.screenshot;
    CGRect area = CGRectUnion([self fixtureRect:first], [self fixtureRect:second]);
    area = CGRectIntersection(area, self.app.frame);
    area.size.height = MIN(CGRectGetHeight(self.app.frame) - CGRectGetMinY(area),
        MAX(CGRectGetHeight(area), 180.0));
    NSUInteger changed = [self changedPixelsInRect:area first:firstShot second:secondShot];
    XCTAssertGreaterThan(changed, 20U, @"Raised priority must change which overlapping layer paints last");
}

- (void)testNativeMenuAndChart {
    XCTSkipUnless([NSProcessInfo.processInfo.environment[@"SDUI_NATIVE_CASES"] boolValue],
                  @"Requires the native fixture batch");
    for (NSString *name in @[@"kit/AppMenuBar", @"charts/AdvancedChart"]) {
        [self launchWithEnvironment:@{@"SDUI_VALIDATION_MODE": @"catalogue-review",
                                     @"SDUI_NATIVE_CASES": @"1", @"SDUI_FIXTURE_NAME": name}];
        NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *s) {
            return [s[@"fixture_name"] isEqual:name] && [s[@"bounds"][@"fixture"][@"height"] doubleValue] > 0;
        }];
        NSDictionary *b = state[@"bounds"][@"fixture"];
        XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
        void (^tap)(CGFloat, CGFloat) = ^(CGFloat x, CGFloat y) {
            [[origin coordinateWithOffset:CGVectorMake([b[@"x"] doubleValue] + x,
                [b[@"y"] doubleValue] + y)] tap];
        };
        if ([name isEqual:@"kit/AppMenuBar"]) {
            XCTAssertEqualObjects(state[@"menu_refresh_count"], @0);
            tap(18, 12);
            [self addAttachment:[XCTAttachment attachmentWithScreenshot:self.app.screenshot]];
            tap(48, 44);
            NSDictionary *after = [self stateAfter:^BOOL(NSDictionary *s) {
                return [s[@"menu_refresh_count"] integerValue] > 0;
            }];
            XCTAssertEqualObjects(after[@"menu_refresh_count"], @1);
        } else {
            tap([b[@"width"] doubleValue] * 0.84, 110);
            NSDictionary *after = [self stateAfter:^BOOL(NSDictionary *s) {
                return [s[@"values"][@"fixture"] isKindOfClass:NSNumber.class];
            }];
            NSArray *events = after[@"events"];
            XCTAssertEqual(events.count, 1U);
            XCTAssertEqualObjects(events.lastObject[@"event"], @"change");
            XCTAssertEqualObjects(events.lastObject[@"value"], after[@"values"][@"fixture"]);
            // Selection is a continuous domain coordinate, between B and C.
            XCTAssertEqualWithAccuracy([after[@"values"][@"fixture"] doubleValue], 1.73, 0.03);
        }
    }
}

- (void)testNativeBatchEventValues {
    XCTSkipUnless([NSProcessInfo.processInfo.environment[@"SDUI_NATIVE_CASES"] boolValue],
                  @"Requires the native fixture batch");
    NSArray *cases = @[
        @[@"navigation/BottomNavBar", @0.75, @24, @"change", @"search"],
        @[@"messaging/MentionText", @68, @14, @"ely:action", @{@"action": @"mention", @"value": @"sam"}],
        @[@"interaction/RovingFocus", @16, @42, @"ely:action", @"two"],
        @[@"finance/DomLadder", @0.18, @247, @"ely:action", @{@"action": @"trade", @"price": @9.75, @"side": @"buy"}],
        @[@"media/TranscriptView", @0.89, @24, @"ely:action", @"swap-speakers"],
        @[@"overlays/DeleteMessageDialog", @0, @0, @"ely:action", @"close"],
        @[@"overlays/DeleteMessageDialog", @0, @0, @"ely:action", @"delete-for-me"],
        @[@"overlays/DeleteMessageDialog", @0, @0, @"ely:action", @"delete-for-everyone"],
        @[@"settings/FeatureFlags", @73, @132, @"change", @{@"new-nav": @NO}]
    ];
    for (NSArray *item in cases) {
        [self launchWithEnvironment:@{@"SDUI_VALIDATION_MODE": @"catalogue-review",
                                     @"SDUI_NATIVE_CASES": @"1", @"SDUI_FIXTURE_NAME": item[0]}];
        NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *s) {
            return [s[@"fixture_name"] isEqual:item[0]] && s[@"bounds"][@"fixture"] != nil;
        }];
        XCTAssertEqualObjects(state[@"fixture_name"], item[0]);
        NSDictionary *b = state[@"bounds"][@"fixture"];
        CGFloat x = [item[1] doubleValue];
        if (x < 1) x *= [b[@"width"] doubleValue];
        XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
        CGFloat y = [b[@"y"] doubleValue] + [item[2] doubleValue];
        x += [b[@"x"] doubleValue];
        if ([item[0] isEqual:@"overlays/DeleteMessageDialog"]) {
            BOOL narrow = CGRectGetWidth(self.app.frame) < 480;
            NSInteger action = [item[4] isEqual:@"close"] ? 0 : ([item[4] isEqual:@"delete-for-me"] ? 1 : 2);
            x = CGRectGetMidX(self.app.frame) + (narrow ? 0 : (action - 1) * 115);
            y = CGRectGetMidY(self.app.frame) + (narrow ? 1 + action * 56 : 58);
        }
        [[origin coordinateWithOffset:CGVectorMake(x, y)] tap];
        NSDictionary *after = [self stateAfter:^BOOL(NSDictionary *s) {
            return [s[@"events"] count] > 0;
        }];
        NSArray *events = after[@"events"];
        if ([item[0] isEqual:@"overlays/DeleteMessageDialog"] && ![item[4] isEqual:@"close"]) {
            XCTAssertEqual(events.count, 2U);
            XCTAssertEqualObjects(events.firstObject[@"event"], @"ely:action");
            XCTAssertEqualObjects(events.firstObject[@"value"], @"close");
        } else {
            XCTAssertEqual(events.count, 1U, @"%@", item[0]);
        }
        XCTAssertEqualObjects(events.lastObject[@"event"], item[3]);
        XCTAssertEqualObjects(events.lastObject[@"value"], item[4]);
        if ([item[3] isEqual:@"change"]) XCTAssertEqualObjects(after[@"values"][@"fixture"], item[4]);
        XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
        screen.name = item[0];
        screen.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:screen];
    }

}

- (void)testNativeTouchMenu {
    XCTSkipUnless([NSProcessInfo.processInfo.environment[@"SDUI_NATIVE_CASES"] boolValue],
                  @"Requires the native fixture batch");
    [self launchWithEnvironment:@{@"SDUI_VALIDATION_MODE": @"catalogue-review",
                                 @"SDUI_NATIVE_CASES": @"1", @"SDUI_FIXTURE_NAME": @"interaction/TouchMenu"}];
    NSDictionary *touchMenu = [self stateAfter:^BOOL(NSDictionary *s) {
        return [s[@"fixture_name"] isEqual:@"interaction/TouchMenu"] && s[@"bounds"][@"fixture"] != nil;
    }];
    NSDictionary *touchMenuBounds = touchMenu[@"bounds"][@"fixture"];
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    XCUICoordinate *touchMenuCenter = [origin coordinateWithOffset:CGVectorMake(
        [touchMenuBounds[@"x"] doubleValue] + 24,
        [touchMenuBounds[@"y"] doubleValue] + [touchMenuBounds[@"height"] doubleValue] / 2.0)];
    [touchMenuCenter pressForDuration:1.2];
    XCUIElement *open = [self firstHittable:[[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @"Open"]]];
    XCTAssertNotNil(open, @"The touch menu must show Open after a long press.");
    [open tap];
    NSDictionary *opened = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    NSDictionary *openEvent = [opened[@"events"] lastObject];
    XCTAssertEqualObjects(openEvent[@"event"], @"ely:action");
    XCTAssertEqualObjects(openEvent[@"value"], @"open");

}

- (void)testNativeDatePicker {
    XCTSkipUnless([NSProcessInfo.processInfo.environment[@"SDUI_NATIVE_CASES"] boolValue],
                  @"Requires the native fixture batch");
    [self launchWithEnvironment:@{@"SDUI_VALIDATION_MODE": @"catalogue-review",
                                 @"SDUI_NATIVE_CASES": @"1", @"SDUI_FIXTURE_NAME": @"kit/DatePickerState"}];
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    NSDictionary *datePicker = [self stateAfter:^BOOL(NSDictionary *s) {
        return [s[@"fixture_name"] isEqual:@"kit/DatePickerState"] && s[@"bounds"][@"fixture"] != nil;
    }];
    NSDictionary *datePickerBounds = datePicker[@"bounds"][@"fixture"];
    [[origin coordinateWithOffset:CGVectorMake(
        [datePickerBounds[@"x"] doubleValue] + [datePickerBounds[@"width"] doubleValue] / 2.0,
        [datePickerBounds[@"y"] doubleValue] + [datePickerBounds[@"height"] doubleValue] / 2.0)] tap];
    // December 17 is Thursday in the third week of this fixed fixture.
    [[origin coordinateWithOffset:CGVectorMake(
        [datePickerBounds[@"x"] doubleValue] + 156,
        [datePickerBounds[@"y"] doubleValue] + 196)] tap];
    NSDictionary *dated = [self stateAfter:^BOOL(NSDictionary *s) {
        return [s[@"values"][@"fixture"] isEqual:@"2026-12-17"];
    }];
    NSDictionary *dateEvent = [dated[@"events"] lastObject];
    XCTAssertEqualObjects(dateEvent[@"event"], @"change");
    XCTAssertEqualObjects(dateEvent[@"value"], @"2026-12-17");

}

- (void)testNativeCanvas {
    XCTSkipUnless([NSProcessInfo.processInfo.environment[@"SDUI_NATIVE_CASES"] boolValue],
                  @"Requires the native fixture batch");
    [self launchWithEnvironment:@{@"SDUI_VALIDATION_MODE": @"catalogue-review",
                                 @"SDUI_NATIVE_CASES": @"1", @"SDUI_FIXTURE_NAME": @"canvas/ToolLayer"}];
    XCUICoordinate *origin = [self.app coordinateWithNormalizedOffset:CGVectorMake(0, 0)];
    NSDictionary *canvas = [self stateAfter:^BOOL(NSDictionary *s) {
        return [s[@"fixture_name"] isEqual:@"canvas/ToolLayer"] && s[@"bounds"][@"fixture"] != nil;
    }];
    NSDictionary *canvasBounds = canvas[@"bounds"][@"fixture"];
    XCUICoordinate *drawStart = [origin coordinateWithOffset:CGVectorMake(
        [canvasBounds[@"x"] doubleValue] + 210, [canvasBounds[@"y"] doubleValue] + 52)];
    XCUICoordinate *drawEnd = [origin coordinateWithOffset:CGVectorMake(
        [canvasBounds[@"x"] doubleValue] + 270, [canvasBounds[@"y"] doubleValue] + 108)];
    [drawStart pressForDuration:0.1 thenDragToCoordinate:drawEnd];
    NSDictionary *drawn = [self stateAfter:^BOOL(NSDictionary *s) { return [s[@"events"] count] > 0; }];
    NSDictionary *draw = [drawn[@"events"] lastObject];
    XCTAssertEqualObjects(draw[@"event"], @"ely:action");
    XCTAssertEqualObjects(draw[@"value"][@"action"], @"draw");
    XCTAssertEqualObjects(draw[@"value"][@"shape"], @"rect");
    XCTAssertGreaterThan([draw[@"value"][@"frame"][@"width"] doubleValue], 0.0);
    XCTAssertGreaterThan([draw[@"value"][@"frame"][@"height"] doubleValue], 0.0);
}

@end
