#import <XCTest/XCTest.h>

@interface SDUIMatrixOrientationUITests : XCTestCase
@end

@implementation SDUIMatrixOrientationUITests

// Matrix runs keep the requested orientation until an explicit portrait restore.
- (void)configureLandscape:(BOOL)landscape appRequest:(BOOL)appRequest {
    if (![NSProcessInfo.processInfo.environment[@"SDUI_MATRIX_CAPTURE"] isEqualToString:@"1"]) {
        XCTSkip(@"Capture coordination helper requires SDUI_MATRIX_CAPTURE=1 in the test runner environment.");
    }
    self.continueAfterFailure = NO;
    XCUIApplication *app = [[XCUIApplication alloc] initWithBundleIdentifier:@"dev.elysdui.gpui.validation"];
    NSMutableDictionary *environment = [@{ @"SDUI_VALIDATION_MODE": @"catalogue-review", @"SDUI_FIXTURE_INDEX": @"929" } mutableCopy];
    if (appRequest) environment[@"SDUI_VALIDATION_ORIENTATION"] = landscape ? @"landscape" : @"portrait";
    if (appRequest) {
        XCUIDevice.sharedDevice.orientation = landscape ? UIDeviceOrientationPortrait : UIDeviceOrientationLandscapeLeft;
    }
    app.launchEnvironment = environment;
    [app launch];
    if (!appRequest) {
        XCUIDevice.sharedDevice.orientation = landscape ? UIDeviceOrientationLandscapeLeft : UIDeviceOrientationPortrait;
    }
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:20];
    NSDictionary *state = nil;
    do {
        XCUIElement *label = app.staticTexts[@"sdui.validation.state"];
        if ([label waitForExistenceWithTimeout:2]) {
            NSString *raw = label.value;
            state = raw ? [NSJSONSerialization JSONObjectWithData:[raw dataUsingEncoding:NSUTF8StringEncoding] options:0 error:nil] : nil;
            double width = [state[@"viewport"][@"width"] doubleValue];
            double height = [state[@"viewport"][@"height"] doubleValue];
            if (appRequest && [state[@"ios_geometry"][@"request_error"] isKindOfClass:NSDictionary.class]) break;
            if (width > 0 && height > 0 && ((width > height) == landscape)) break;
        }
        [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.05]];
    } while ([deadline timeIntervalSinceNow] > 0);
    double width = [state[@"viewport"][@"width"] doubleValue];
    double height = [state[@"viewport"][@"height"] doubleValue];
    NSString *expectedBuild = NSProcessInfo.processInfo.environment[@"SDUI_EXPECTED_BUILD_ID"];
    if (expectedBuild.length) XCTAssertEqualObjects(state[@"build_id"], expectedBuild);
    XCTAttachment *snapshot = [XCTAttachment attachmentWithString:[state description]];
    snapshot.name = @"orientation-state";
    snapshot.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:snapshot];
    XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:app.screenshot];
    screen.lifetime = XCTAttachmentLifetimeKeepAlways;
    [self addAttachment:screen];
    if (appRequest) {
        XCTAssertEqualObjects(state[@"ios_geometry"][@"requested_orientation"], landscape ? @"landscape" : @"portrait");
        id error = state[@"ios_geometry"][@"request_error"];
        if ([error isKindOfClass:NSDictionary.class]) {
            NSDictionary *denial = error;
            NSInteger code = [denial[@"code"] integerValue];
            BOOL unsupportedWindowMode = [denial[@"domain"] isEqual:@"UISceneErrorDomain"] && (code == 100 || code == 101);
            XCTAssertTrue(unsupportedWindowMode, @"Unexpected scene geometry error: %@", denial);
            XCTAssertGreaterThan([denial[@"message"] length], 0U);
            if (unsupportedWindowMode) {
                XCTSkip(@"Programmatic orientation was explicitly refused by this OS/window mode: %@. Device rotation is verified separately.", denial);
            }
        }
    }
    XCTAssertGreaterThan(width, 0);
    XCTAssertGreaterThan(height, 0);
    XCTAssertEqual(width > height, landscape);
    if (appRequest) {
        XCTAssertEqualObjects(state[@"ios_geometry"][@"requested_orientation"], landscape ? @"landscape" : @"portrait");
        XCTAssertEqualObjects(state[@"ios_geometry"][@"request_error"], NSNull.null);
    }

}

- (void)testRequestAppLandscapeForMatrixCapture { [self configureLandscape:YES appRequest:YES]; }
- (void)testRequestAppPortraitForMatrixCapture { [self configureLandscape:NO appRequest:YES]; }
- (void)testSetLandscapeForMatrixCapture { [self configureLandscape:YES appRequest:NO]; }
- (void)testRestorePortraitAfterMatrixCapture { [self configureLandscape:NO appRequest:NO]; }
@end
