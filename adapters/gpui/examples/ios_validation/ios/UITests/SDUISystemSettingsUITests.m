#import <XCTest/XCTest.h>

@interface SDUISystemSettingsUITests : XCTestCase
@end

@implementation SDUISystemSettingsUITests
- (NSDictionary *)state:(XCUIApplication *)app {
    XCUIElement *state = app.staticTexts[@"sdui.validation.state"];
    XCTAssertTrue([state waitForExistenceWithTimeout:10]);
    NSError *error = nil;
    NSDictionary *value = [NSJSONSerialization JSONObjectWithData:[state.value dataUsingEncoding:NSUTF8StringEncoding] options:0 error:&error];
    XCTAssertNil(error);
    XCTAssertTrue([value isKindOfClass:NSDictionary.class]);
    NSString *expectedBuild = NSProcessInfo.processInfo.environment[@"SDUI_EXPECTED_BUILD_ID"];
    if (expectedBuild.length) XCTAssertEqualObjects(value[@"build_id"], expectedBuild);
    return value;
}

- (BOOL)motionEnabled:(XCUIElement *)toggle {
    return [[toggle.value description] boolValue];
}
- (void)setMotion:(BOOL)enabled toggle:(XCUIElement *)toggle {
    for (NSUInteger attempt = 0; attempt < 2 && [self motionEnabled:toggle] != enabled; attempt++) {
        XCTAssertTrue([toggle waitForExistenceWithTimeout:5]);
        XCTAssertTrue(toggle.isHittable);
        [[toggle coordinateWithNormalizedOffset:CGVectorMake(0.9,0.5)] tap];
        NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:5];
        while ([self motionEnabled:toggle] != enabled && deadline.timeIntervalSinceNow > 0) {
            [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.1]];
        }
    }
    XCTAssertEqual([self motionEnabled:toggle], enabled);
}

- (XCUIElement *)motionToggle:(XCUIApplication *)settings {
    XCUIElement *reduceMotion = [settings.switches matchingPredicate:[NSPredicate predicateWithFormat:@"identifier == %@ OR label IN %@", @"REDUCE_MOTION", @[@"Reduce Motion", @"동작 줄이기"]]].firstMatch;
    if (!reduceMotion.exists) {
        XCUIElement *motion = [settings.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label IN %@", @[@"Motion", @"동작"]]].firstMatch;
        if (!motion.exists) {
            for (NSUInteger i=0;i<5;i++) [settings swipeDown];
            XCUIElement *accessibility = [settings.buttons matchingPredicate:[NSPredicate predicateWithFormat:@"label CONTAINS[c] %@ OR label CONTAINS %@", @"Accessibility", @"손쉬운"]].firstMatch;
            for (NSUInteger i=0;i<6 && !accessibility.isHittable;i++) [settings swipeUp];
            XCTAssertTrue([accessibility waitForExistenceWithTimeout:5]);
            [accessibility tap];
        }
        XCTAssertTrue([motion waitForExistenceWithTimeout:5]);
        [motion tap];
    }
    XCTAssertTrue([reduceMotion waitForExistenceWithTimeout:5]);
    return reduceMotion;
}

- (void)testSystemReduceMotionPropagatesToRenderer {
    self.continueAfterFailure = NO;
    XCUIApplication *settings = [[XCUIApplication alloc] initWithBundleIdentifier:@"com.apple.Preferences"];
    [settings launch];
    XCUIElement *reduceMotion = [self motionToggle:settings];
    BOOL original = [self motionEnabled:reduceMotion];
    XCUIApplication *app = [[XCUIApplication alloc] initWithBundleIdentifier:@"dev.elysdui.gpui.validation"];
    @try {
        for (NSNumber *enabled in @[@YES, @NO, @YES, @NO]) {
            [settings activate];
            [self setMotion:enabled.boolValue toggle:reduceMotion];
            XCTAttachment *settingsScreen = [XCTAttachment attachmentWithScreenshot:settings.screenshot];
            settingsScreen.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:settingsScreen];
            [app terminate];
            app.launchEnvironment = @{ @"SDUI_VALIDATION_MODE": @"controls" };
            [app launch];
            NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:8];
            NSDictionary *state;
            do {
                state = [self state:app];
                if ([state[@"reduced_motion"] isEqual:enabled]) break;
                [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.1]];
            } while (deadline.timeIntervalSinceNow > 0);
            XCTAttachment *attachment = [XCTAttachment attachmentWithString:state.description];
            attachment.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:attachment];
            XCTAssertEqualObjects(state[@"system_reduce_motion"], enabled);
            XCTAssertEqualObjects(state[@"reduced_motion"], enabled);
        }
    } @finally {
        [settings activate];
        [self setMotion:original toggle:reduceMotion];
        [app activate];
    }
}
- (void)configureMatrixMotion:(BOOL)enabled {
    if (![NSProcessInfo.processInfo.environment[@"SDUI_MATRIX_CAPTURE"] isEqualToString:@"1"]) {
        XCTSkip(@"Capture coordination helper requires SDUI_MATRIX_CAPTURE=1 in the test runner environment.");
    }
    self.continueAfterFailure = NO;
    XCUIApplication *settings = [[XCUIApplication alloc] initWithBundleIdentifier:@"com.apple.Preferences"];
    [settings launch];
    [self setMotion:enabled toggle:[self motionToggle:settings]];
    XCUIApplication *app = [[XCUIApplication alloc] initWithBundleIdentifier:@"dev.elysdui.gpui.validation"];
    [app terminate];
    app.launchEnvironment = @{ @"SDUI_VALIDATION_MODE": @"controls" };
    [app launch];
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:8];
    NSDictionary *state;
    do {
        state = [self state:app];
        if ([state[@"system_reduce_motion"] boolValue] == enabled && [state[@"reduced_motion"] boolValue] == enabled) break;
        [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.1]];
    } while (deadline.timeIntervalSinceNow > 0);
    XCTAssertEqualObjects(state[@"system_reduce_motion"], @(enabled));
    XCTAssertEqualObjects(state[@"reduced_motion"], @(enabled));
}

// These helpers intentionally retain the selected OS setting for capture.
// Every capture session must run the matching disable helper on completion.
- (void)testEnableReduceMotionForMatrixCapture { [self configureMatrixMotion:YES]; }
- (void)testDisableReduceMotionForMatrixCapture { [self configureMatrixMotion:NO]; }

@end
