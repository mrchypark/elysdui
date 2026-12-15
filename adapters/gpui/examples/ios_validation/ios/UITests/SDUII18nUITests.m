#import <XCTest/XCTest.h>

@interface SDUII18nUITests : XCTestCase
@property(nonatomic) XCUIApplication *app;
@end

@implementation SDUII18nUITests

- (void)setUp {
    self.continueAfterFailure = NO;
    self.app = [[XCUIApplication alloc] initWithBundleIdentifier:@"dev.elysdui.gpui.validation"];
}

- (void)launchProviderWithProps:(NSString *)props {
    if (self.app.state != XCUIApplicationStateNotRunning) [self.app terminate];
    self.app.launchEnvironment = @{
        @"SDUI_VALIDATION_MODE": @"input-settings",
        @"SDUI_INPUT_TYPE": @"i18n/I18nProvider",
        @"SDUI_INPUT_PROPS": props,
    };
    [self.app launch];
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"bounds"][@"settings-input"] isKindOfClass:NSDictionary.class]
            && candidate[@"error"] == NSNull.null;
    }];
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

- (XCUIElement *)accessibleElementNamed:(NSString *)name {
    NSPredicate *predicate = [NSPredicate predicateWithFormat:@"label == %@ OR value == %@", name, name];
    return [[self.app descendantsMatchingType:XCUIElementTypeAny] matchingPredicate:predicate].firstMatch;
}

- (void)tapAccessibleElementNamed:(NSString *)name {
    XCUIElement *element = [self accessibleElementNamed:name];
    XCTAssertTrue([element waitForExistenceWithTimeout:5], @"Missing native accessibility element %@.", name);
    XCTAssertTrue(element.isHittable, @"Native accessibility element %@ is not hittable.", name);
    [element tap];
}

- (NSString *)providerPropsWithDisabled:(BOOL)disabled includeFrenchCatalog:(BOOL)includeFrenchCatalog {
    NSString *french = includeFrenchCatalog
        ? @",\"fr-FR\":{\"welcome\":\"Bonjour {name}\"}"
        : @"";
    return [NSString stringWithFormat:
        @"{\"locale\":\"en-US\",\"rtl\":\"false\",\"disabled\":%@,\"options\":[{\"value\":\"en-US\",\"label\":\"English (US)\"},{\"value\":\"hi-IN\",\"label\":\"Hindi (India)\"},{\"value\":\"fr-FR\",\"label\":\"French (France)\"}],\"catalogs\":\"{\\\"en-US\\\":{\\\"welcome\\\":\\\"Welcome {name}\\\"},\\\"hi-IN\\\":{\\\"welcome\\\":\\\"Namaste {name}\\\"}%@}\",\"messageItems\":[{\"key\":\"welcome\",\"args\":\"{\\\"name\\\":\\\"Ada\\\"}\"}],\"value\":1,\"decimals\":\"0\"}",
        disabled ? @"true" : @"false", french];
}

- (void)assertEvent:(NSDictionary *)state locale:(NSString *)locale message:(NSString *)message count:(NSUInteger)count {
    NSArray *events = state[@"events"];
    XCTAssertEqual(events.count, count);
    NSDictionary *event = events.lastObject;
    XCTAssertEqualObjects(event[@"node_id"], @"settings-input");
    XCTAssertEqualObjects(event[@"component_type"], @"i18n/I18nProvider");
    XCTAssertEqualObjects(event[@"event"], @"ely:change");
    XCTAssertEqualObjects(event[@"value"], (@{
        @"locale": locale,
        @"direction": @"ltr",
        @"messages": @[message],
    }));
}

- (void)testI18nProviderSelectsOutsideSevenLocaleThroughNativeAccessibility {
    [self launchProviderWithProps:[self providerPropsWithDisabled:NO includeFrenchCatalog:NO]];
    XCTAssertTrue([[self accessibleElementNamed:@"Welcome Ada"] waitForExistenceWithTimeout:5]);

    [self tapAccessibleElementNamed:@"Locale"];
    [self tapAccessibleElementNamed:@"Hindi (India)"];

    XCUIElement *localized = [self accessibleElementNamed:@"Namaste Ada"];
    XCTAssertTrue([localized waitForExistenceWithTimeout:5]);
    XCTAssertTrue(localized.isHittable);
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == 1;
    }];
    [self assertEvent:state locale:@"hi-IN" message:@"Namaste Ada" count:1];
}

- (void)testI18nProviderRollsBackInvalidCatalogThenRecoversThroughNativeSelect {
    [self launchProviderWithProps:[self providerPropsWithDisabled:NO includeFrenchCatalog:NO]];
    [self tapAccessibleElementNamed:@"Locale"];
    [self tapAccessibleElementNamed:@"Hindi (India)"];
    NSDictionary *selected = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == 1;
    }];
    [self assertEvent:selected locale:@"hi-IN" message:@"Namaste Ada" count:1];

    [self tapAccessibleElementNamed:@"Locale"];
    [self tapAccessibleElementNamed:@"French (France)"];
    XCUIElement *error = [self accessibleElementNamed:@"No catalog for fr-FR."];
    XCTAssertTrue([error waitForExistenceWithTimeout:5]);
    XCTAssertTrue([[self accessibleElementNamed:@"Namaste Ada"] exists], @"The rendered catalog must remain on the last valid locale.");
    NSDictionary *rejected = [self state];
    [self assertEvent:rejected locale:@"hi-IN" message:@"Namaste Ada" count:1];

    [self tapAccessibleElementNamed:@"Locale"];
    [self tapAccessibleElementNamed:@"English (US)"];
    XCUIElement *recovered = [self accessibleElementNamed:@"Welcome Ada"];
    XCTAssertTrue([recovered waitForExistenceWithTimeout:5]);
    NSDictionary *state = [self stateAfter:^BOOL(NSDictionary *candidate) {
        return [candidate[@"events"] count] == 2;
    }];
    [self assertEvent:state locale:@"en-US" message:@"Welcome Ada" count:2];
}

- (void)testI18nProviderDisabledSelectDoesNotOpenOrEmit {
    [self launchProviderWithProps:[self providerPropsWithDisabled:YES includeFrenchCatalog:NO]];
    XCUIElement *locale = self.app.otherElements[@"Locale"];
    XCTAssertTrue([locale waitForExistenceWithTimeout:5]);
    XCTAssertEqualObjects(locale.value, @"English (US)");
    XCTAssertFalse(locale.enabled);
    [[locale coordinateWithNormalizedOffset:CGVectorMake(0.5, 0.5)] tap];
    XCTAssertFalse([self accessibleElementNamed:@"Hindi (India)"].exists);
    XCTAssertTrue([[self accessibleElementNamed:@"Welcome Ada"] exists]);
    XCTAssertEqual([[self state][@"events"] count], 0U);
}

@end
