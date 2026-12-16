use byteguard::{compare, Access, Finding, Inventory};

#[test]
fn reordered_input_matches() {
    let baseline =
        Inventory::parse("GET\t/health\tpublic\nPOST\t/orders\tpolicy:orders.create\n").unwrap();
    let actual = Inventory::parse(
        "# Generated\r\nPOST\t/orders\tpolicy:orders.create\r\nGET\t/health\tpublic\r\n",
    )
    .unwrap();
    assert_eq!(baseline.len(), 2);
    assert!(compare(&baseline, &actual).is_empty());
}

#[test]
fn detects_authentication_downgrade() {
    let expected = Inventory::parse("GET\t/orders\tauthenticated").unwrap();
    let actual = Inventory::parse("GET\t/orders\tpublic").unwrap();
    assert!(matches!(
        compare(&expected, &actual).as_slice(),
        [Finding::Changed {
            expected: Access::Authenticated,
            actual: Access::Public,
            ..
        }]
    ));
}

#[test]
fn detects_named_policy_change() {
    let expected = Inventory::parse("POST\t/orders\tpolicy:orders.create").unwrap();
    let actual = Inventory::parse("POST\t/orders\tpolicy:orders.read").unwrap();
    assert!(matches!(
        compare(&expected, &actual).as_slice(),
        [Finding::Changed { .. }]
    ));
}

#[test]
fn detects_stronger_policy_for_explicit_review() {
    let expected = Inventory::parse("GET\t/orders\tpublic").unwrap();
    let actual = Inventory::parse("GET\t/orders\tauthenticated").unwrap();
    assert_eq!(compare(&expected, &actual).len(), 1);
}

#[test]
fn reports_missing_and_new_routes_deterministically() {
    let expected = Inventory::parse("GET\t/z\tpublic\nGET\t/a\tpublic").unwrap();
    let actual = Inventory::parse("POST\t/new\tauthenticated").unwrap();
    let messages: Vec<_> = compare(&expected, &actual)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        messages,
        vec![
            "MISSING GET /a: expected public",
            "MISSING GET /z: expected public",
            "UNDECLARED POST /new: observed authenticated",
        ]
    );
}

#[test]
fn rejects_duplicate_routes_even_if_access_matches() {
    let error = Inventory::parse("GET\t/a\tpublic\nGET\t/a\tpublic").unwrap_err();
    assert_eq!(error.line, Some(2));
    assert!(error.message.contains("duplicate"));
}

#[test]
fn rejects_malformed_or_ambiguous_input() {
    for input in [
        "",
        "# comments only",
        "GET /a public",
        "GET\t/a",
        "GET\t/a\tpublic\textra",
        "get\t/a\tpublic",
        "*\t/a\tpublic",
        "GET\ta\tpublic",
        "GET\t//a\tpublic",
        "GET\t/a?q=1\tpublic",
        "GET\t/a#fragment\tpublic",
        "GET\t/a b\tpublic",
        "GET\t/a\\b\tpublic",
        "GET\t/a\tpolicy:",
        "GET\t/a\tpolicy:a b",
        "GET\t/a\tunknown",
    ] {
        assert!(
            Inventory::parse(input).is_err(),
            "accepted invalid input: {input:?}"
        );
    }
}

#[test]
fn treats_methods_and_exact_paths_as_distinct() {
    let routes = Inventory::parse(
        "GET\t/a\tpublic\nHEAD\t/a\tpublic\nGET\t/a/\tauthenticated\nGET\t/a/{id}\tpolicy:read",
    )
    .unwrap();
    assert_eq!(routes.len(), 4);
    assert!(routes
        .routes()
        .any(|(route, _)| route.method() == "HEAD" && route.path() == "/a"));
}
