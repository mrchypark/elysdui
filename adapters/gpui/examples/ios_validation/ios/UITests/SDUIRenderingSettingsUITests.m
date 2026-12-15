#import <XCTest/XCTest.h>

@interface SDUIRenderingSettingsUITests : XCTestCase
@property(nonatomic) XCUIApplication *app;
@end

@implementation SDUIRenderingSettingsUITests

- (void)setUp {
    self.continueAfterFailure = NO;
    self.app = [[XCUIApplication alloc] initWithBundleIdentifier:@"dev.elysdui.gpui.validation"];
}

- (void)tearDown {
    if (self.testRun.failureCount > 0 && self.app.state != XCUIApplicationStateNotRunning) {
        XCTAttachment *screen = [XCTAttachment attachmentWithScreenshot:self.app.screenshot];
        screen.name = @"settings-renderer-failure";
        screen.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:screen];
        XCTAttachment *tree = [XCTAttachment attachmentWithString:self.app.debugDescription];
        tree.name = @"settings-renderer-accessibility";
        tree.lifetime = XCTAttachmentLifetimeKeepAlways;
        [self addAttachment:tree];
        XCUIElement *state = self.app.staticTexts[@"sdui.validation.state"];
        if (state.exists && state.value) {
            XCTAttachment *snapshot = [XCTAttachment attachmentWithString:state.value];
            snapshot.name = @"settings-renderer-state";
            snapshot.lifetime = XCTAttachmentLifetimeKeepAlways;
            [self addAttachment:snapshot];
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

- (void)launchSettings:(NSString *)props {
    if (self.app.state != XCUIApplicationStateNotRunning) [self.app terminate];
    self.app.launchEnvironment = @{
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"settings/SettingsLayout",
        @"SDUI_INPUT_PROPS": props,
    };
    [self.app launch];
    NSDictionary *state = [self state];
    XCTAssertEqualObjects(state[@"error"], NSNull.null);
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
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:8];
    NSDictionary *state = nil;
    do {
        state = [self state];
        if (condition(state)) return state;
        [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.05]];
    } while (deadline.timeIntervalSinceNow > 0);
    return state;
}

- (void)scrollToVisible:(XCUIElement *)element {
    for (NSUInteger attempt = 0; attempt < 8; attempt++) {
        if (element.exists && element.isHittable && CGRectIntersectsRect(element.frame, self.app.frame)) return;
        [self.app swipeUp];
    }
    XCTAssertTrue(element.isHittable, @"Expected real native control %@ to be visible.", element);
}

- (void)tapVisible:(XCUIElement *)element {
    XCTAssertTrue([element waitForExistenceWithTimeout:5]);
    [self scrollToVisible:element];
    [element tap];
}

- (XCUIElement *)elementWithLabel:(NSString *)label {
    return [[self.app descendantsMatchingType:XCUIElementTypeAny]
        matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", label]].firstMatch;
}

- (void)tapVisibleKey:(NSString *)label {
    for (NSUInteger attempt = 0; attempt < 4; attempt++) {
        NSPredicate *predicate = [NSPredicate predicateWithFormat:@"identifier == %@ OR label == %@", label, label];
        XCUIElement *key = [[self.app descendantsMatchingType:XCUIElementTypeKey] matchingPredicate:predicate].firstMatch;
        if (!key.exists && [label isEqualToString:@"space"]) {
            key = [[self.app descendantsMatchingType:XCUIElementTypeKey] matchingPredicate:[NSPredicate predicateWithFormat:@"label == %@", @" "]].firstMatch;
        }
        if (key.exists && key.isHittable && CGRectIntersectsRect(key.frame, self.app.frame)) {
            [key tap];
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

- (void)assertOnlyEvent:(NSDictionary *)state event:(NSString *)event value:(NSDictionary *)value {
    NSArray *events = state[@"events"];
    XCTAssertEqual(events.count, 1U);
    NSDictionary *actual = events.firstObject;
    XCTAssertEqualObjects(actual[@"node_id"], @"settings-input");
    XCTAssertEqualObjects(actual[@"component_type"], @"settings/SettingsLayout");
    XCTAssertEqualObjects(actual[@"event"], event);
    XCTAssertEqualObjects(actual[@"value"], value);
    XCTAssertEqualObjects(state[@"error"], NSNull.null);
}

- (void)testProxyApplyEmitsTheFrameworkActionWithoutChangingOSProxy {
    [self launchSettings:@"{\"items\":[{\"label\":\"Network\",\"fields\":[{\"name\":\"proxy\",\"label\":\"Proxy\",\"type\":\"proxy\",\"value\":\"system\"}]}]}"];

    [self tapVisible:self.app.switches[@"Manual"]];
    XCTAssertTrue([[self elementWithLabel:@"Host"] waitForExistenceWithTimeout:3]);
    XCTAssertTrue([[self elementWithLabel:@"Port"] waitForExistenceWithTimeout:3]);
    [self tapVisible:self.app.switches[@"System"]];
    [self tapVisible:self.app.buttons[@"Apply"]];

    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == 1;
    }];
    [self assertOnlyEvent:state
                     event:@"ely:action"
                     value:@{
                         @"action": @"apply-proxy",
                         @"value": @"system",
                         @"proxy": @{ @"mode": @"system", @"host": @"", @"port": @0, @"bypass": @[] },
                     }];
}

- (void)testMatrixCheckboxEmitsItsExactSettingChange {
    [self launchSettings:@"{\"items\":[{\"label\":\"Notifications\",\"fields\":[{\"name\":\"notifications\",\"label\":\"Notifications\",\"type\":\"matrix\",\"columns\":[\"App\",\"Email\"],\"options\":[{\"label\":\"Mentions\",\"cells\":[{\"name\":\"mentions_app\",\"checked\":true},{\"name\":\"mentions_email\"}]}]}]}]}"];

    XCUIElement *email = self.app.switches[@"Email"];
    XCTAssertTrue([email waitForExistenceWithTimeout:5]);
    XCTAssertTrue(email.enabled);
    [self tapVisible:email];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == 1;
    }];
    [self assertOnlyEvent:state
                     event:@"change-setting"
                     value:@{ @"key": @"mentions_email", @"value": @"on", @"checked": @YES }];
}

- (void)testSettingsActionsEmitExactFrameworkPayloads {
    [self launchSettings:@"{\"items\":[{\"label\":\"Storage\",\"fields\":[{\"name\":\"files\",\"label\":\"Import and export\",\"type\":\"actions\",\"options\":[{\"label\":\"Export settings\",\"action\":\"export-settings\",\"value\":\"archive\"},{\"label\":\"Import settings\",\"action\":\"import-settings\",\"value\":\"restore\"}]}]}]}"];

    [self tapVisible:[self elementWithLabel:@"Export settings"]];
    [self tapVisible:[self elementWithLabel:@"Import settings"]];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == 2;
    }];
    NSArray *events = state[@"events"];
    XCTAssertEqualObjects(events[0][@"node_id"], @"settings-input");
    XCTAssertEqualObjects(events[0][@"component_type"], @"settings/SettingsLayout");
    XCTAssertEqualObjects(events[0][@"event"], @"ely:action");
    XCTAssertEqualObjects(events[0][@"value"], (@{ @"action": @"export-settings", @"value": @"archive" }));
    XCTAssertEqualObjects(events[1][@"node_id"], @"settings-input");
    XCTAssertEqualObjects(events[1][@"component_type"], @"settings/SettingsLayout");
    XCTAssertEqualObjects(events[1][@"event"], @"ely:action");
    XCTAssertEqualObjects(events[1][@"value"], (@{ @"action": @"import-settings", @"value": @"restore" }));
    XCTAssertEqualObjects(state[@"error"], NSNull.null);
}

- (void)testResetToDefaultsEmitsTheActualSizeDefault {
    [self launchSettings:@"{\"items\":[{\"label\":\"Appearance\",\"fields\":[{\"name\":\"size\",\"label\":\"Font size\",\"type\":\"range\",\"value\":16,\"default\":14,\"min\":11,\"max\":20},{\"name\":\"defaults\",\"label\":\"Defaults\",\"type\":\"defaults\"}]}]}"];

    XCUIElement *reset = [self elementWithLabel:@"Reset to defaults"];
    XCTAssertTrue([reset waitForExistenceWithTimeout:5]);
    XCTAssertTrue(reset.enabled);
    [self tapVisible:reset];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == 1;
    }];
    [self assertOnlyEvent:state
                     event:@"change-setting"
                     value:@{ @"key": @"size", @"value": @14, @"checked": @NO }];
}

- (void)testShortcutSearchFiltersNativeRowsWithoutEmittingSDUIEvent {
    [self launchSettings:@"{\"items\":[{\"label\":\"Keyboard\",\"fields\":[{\"name\":\"shortcuts\",\"label\":\"Keyboard shortcuts\",\"type\":\"shortcuts\",\"options\":[{\"group\":\"General\",\"label\":\"Command palette\",\"value\":\"cmd-shift-p\"},{\"group\":\"Editing\",\"label\":\"Find\",\"value\":\"cmd-f\"}]}]}]}"];

    XCTAssertTrue([[self elementWithLabel:@"Command palette"] waitForExistenceWithTimeout:5]);
    XCUIElement *search = [self textEntryWithLabel:@"Search keyboard shortcuts"];
    [self tapVisible:search];
    for (NSString *key in @[@"f", @"i", @"n", @"d"]) [self tapVisibleKey:key];
    XCTAssertTrue([[self elementWithLabel:@"Find"] waitForExistenceWithTimeout:5]);
    XCTAssertFalse([self elementWithLabel:@"Command palette"].exists);
    XCTAssertEqual([[self state][@"events"] count], 0U);
}

- (void)testStorageClearProvesExpiryThenUsesOneNativeDoubleTapAndLeavesCallerDisplayUntilHostResponse {
    [self launchSettings:@"{\"items\":[{\"label\":\"Storage\",\"fields\":[{\"name\":\"cache\",\"label\":\"Cache\",\"type\":\"storage\",\"value\":\"312 MiB\",\"clearable\":true}]}]}"];

    XCUIElement *clear = [self elementWithLabel:@"Clear"];
    XCTAssertTrue([clear waitForExistenceWithTimeout:5]);
    [clear tap];
    XCUIElement *confirm = [self elementWithLabel:@"Click again to confirm"];
    NSDictionary *armed = [self state];
    XCTAssertEqual([armed[@"events"] count], 0U);
    XCTAssertTrue([confirm waitForExistenceWithTimeout:2]);
    XCTAssertTrue([self elementWithLabel:@"312 MiB"].exists);

    XCUIElement *clearAfterExpiry = [self elementWithLabel:@"Clear"];
    XCTAssertTrue([clearAfterExpiry waitForExistenceWithTimeout:5]);
    NSDictionary *expired = [self state];
    XCTAssertEqual([expired[@"events"] count], 0U);
    XCTAssertTrue([self elementWithLabel:@"312 MiB"].exists);

    [clearAfterExpiry doubleTap];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == 1;
    }];
    [self assertOnlyEvent:state
                     event:@"ely:action"
                     value:@{ @"action": @"clear-storage", @"value": @"cache" }];
    XCTAssertTrue([self elementWithLabel:@"312 MiB"].exists);
}

- (void)testDisabledSettingsControlsAreInert {
    [self launchSettings:@"{\"disabled\":true,\"items\":[{\"label\":\"Advanced\",\"fields\":[{\"name\":\"notifications\",\"label\":\"Notifications\",\"type\":\"matrix\",\"columns\":[\"Email\"],\"options\":[{\"label\":\"Mentions\",\"cells\":[{\"name\":\"mentions_email\",\"checked\":true}]}]},{\"name\":\"files\",\"label\":\"Import and export\",\"type\":\"actions\",\"options\":[{\"label\":\"Export settings\",\"action\":\"export-settings\"}]},{\"name\":\"size\",\"label\":\"Font size\",\"type\":\"range\",\"value\":16,\"default\":14,\"min\":11,\"max\":20},{\"name\":\"defaults\",\"label\":\"Defaults\",\"type\":\"defaults\"},{\"name\":\"cache\",\"label\":\"Cache\",\"type\":\"storage\",\"value\":\"312 MiB\",\"clearable\":true},{\"name\":\"shortcuts\",\"label\":\"Keyboard shortcuts\",\"type\":\"shortcuts\",\"options\":[{\"group\":\"General\",\"label\":\"Find\",\"value\":\"cmd-f\"}]}]}]}"];

    XCUIElement *email = self.app.switches[@"Email"];
    XCTAssertTrue([email waitForExistenceWithTimeout:5]);
    XCTAssertFalse(email.enabled);
    XCUIElement *exportButton = [self elementWithLabel:@"Export settings"];
    XCTAssertTrue([exportButton waitForExistenceWithTimeout:5]);
    XCTAssertFalse(exportButton.enabled);
    XCUIElement *reset = [self elementWithLabel:@"Reset to defaults"];
    XCTAssertTrue([reset waitForExistenceWithTimeout:5]);
    XCTAssertFalse(reset.enabled);
    XCUIElement *clear = [self elementWithLabel:@"Clear"];
    XCTAssertTrue([clear waitForExistenceWithTimeout:5]);
    XCTAssertFalse(clear.enabled);
    XCTAssertTrue([[self elementWithLabel:@"312 MiB"] waitForExistenceWithTimeout:5]);
    XCUIElement *shortcutSearch = [self textEntryWithLabel:@"Search keyboard shortcuts"];
    XCTAssertTrue([shortcutSearch waitForExistenceWithTimeout:5]);
    XCTAssertFalse(shortcutSearch.enabled);

    [[email coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.5)] tap];
    [[exportButton coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.5)] tap];
    XCTAssertEqual([[self state][@"events"] count], 0U);
}

@end
