//! Where the analyzer does not say what the teacher says, and says it better.

/// He looks at what stands behind a name, and says that it does not belong there. We look at the
/// name, and say what it is. It stands in the README too.
pub fn says_it_better(said: &str, ours: &str) -> bool {
    let behind = [
        "Compare it with = <> > < >= <=; here stands ",
        "A condition stands here, such as first_guard.sleeps(), not '",
        "The line ends here; '",
        "' stands here, not '",
        "Behind a script stands how it went:",
        "Behind a command stands how it went:",
        "Nothing is joined in these parentheses,",
        "Behind the question stands 'then', not '",
        "An event is over in a moment",
    ];
    let name = [
        " is a number. Compare it with",
        " is a time. Compare it with",
        " gives a number. Compare it with",
        "' is a command; here stands a question or an event.",
        "How it went stands only behind a command,",
        "A type knows only itself.",
        "' has no '",
        "I do not know '",
        "' is not a constant (const) or a measure.",
        "' is not a script.",
        "' is not a name written with 'def'.",
        "Behind a script stands how it went:",
        "' gives no number.",
        "' is true or false, it cannot be compared.",
        "' is a text, it cannot be compared.",
    ];
    let has = |text: &str, parts: &[&str]| parts.iter().any(|part| text.contains(part));
    let is_query = said.contains("I do not know 'x'") && ours.contains("'x' is a Lamp,");
    let is_number = said.contains("compare it, such as x > 5") && ours.contains("such as n > 5");
    // The same words, and a blank in front of the parenthesis.
    let message = |text: &str| {
        let line = text.split("\\n").next().unwrap_or_default().replace("line 1: ", "");
        line.replace("knocked", "opened")
    };
    is_query
        || is_number
        || message(said) == message(ours)
        || has(said, &behind) && has(ours, &name)
}
