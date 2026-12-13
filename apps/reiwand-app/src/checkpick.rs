pub const ONLY: &str = "REIWAND_APP_CHECK_ONLY";
pub const LIST: &str = "--list";
const MARK: &str = "reiwand-check listed ";

pub fn parse(args: &[String]) -> Result<(Vec<String>, bool), String> {
    let list = args.iter().any(|a| a == LIST);
    let patterns: Vec<String> = args.iter().filter(|a| *a != LIST).cloned().collect();
    match patterns.iter().find(|p| p.is_empty() || p.starts_with('-') || p.contains(char::is_whitespace)) {
        Some(bad) => Err(format!("reiwand-app: --check takes unit names or patterns, not “{bad}”")),
        None => Ok((patterns, list)),
    }
}

pub fn only(patterns: &[String], list: bool) -> Option<String> {
    if list { Some(LIST.to_owned()) } else { (!patterns.is_empty()).then(|| patterns.join(" ")) }
}

pub fn allowed(unit: &str) -> bool {
    let Ok(only) = std::env::var(ONLY) else { return true };
    eprintln!("{MARK}{unit}");
    if only == LIST {
        return false;
    }
    only.split(' ').any(|pattern| matches(pattern, unit))
}

pub fn listing(line: &str) -> bool {
    line.starts_with(MARK)
}

pub fn unmatched(patterns: &[String], units: &[String]) -> Vec<String> {
    patterns.iter().filter(|p| !units.iter().any(|unit| matches(p, unit))).cloned().collect()
}

pub fn matches(pattern: &str, name: &str) -> bool {
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    let (mut at, mut on, mut star, mut back) = (0, 0, None, 0);
    while on < n.len() {
        if at < p.len() && (p[at] == '?' || p[at] == n[on]) {
            (at, on) = (at + 1, on + 1);
        } else if at < p.len() && p[at] == '*' {
            (star, back, at) = (Some(at), on, at + 1);
        } else if let Some(s) = star {
            (at, back) = (s + 1, back + 1);
            on = back;
        } else {
            return false;
        }
    }
    p[at..].iter().all(|c| *c == '*')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_match_whole_unit_names() {
        assert!(matches("scene.*", "scene.particles"));
        assert!(matches("scene.clock", "scene.clock"));
        assert!(!matches("scene", "scene.clock"));
        assert!(matches("*clock", "scene.clock"));
        assert!(matches("page.?ettings", "page.settings"));
        assert!(matches("*", "image"));
        assert!(!matches("keys.*", "scene.keys"));
        assert!(matches("a*b*c", "a-x-b-y-c"));
    }

    #[test]
    fn a_pattern_that_names_no_unit_is_told_before_the_walk() {
        let names = |list: &[&str]| list.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
        let units = names(&["page.settings", "scene.clock"]);
        assert_eq!(unmatched(&names(&["settings", "scene.*"]), &units), names(&["settings"]));
        assert!(unmatched(&names(&["page.settings"]), &units).is_empty());
    }

    #[test]
    fn the_arguments_choose_patterns_or_a_list() {
        let args = |list: &[&str]| list.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
        assert_eq!(parse(&args(&[])), Ok((vec![], false)));
        assert_eq!(parse(&args(&["scene.*", "image"])), Ok((args(&["scene.*", "image"]), false)));
        assert_eq!(parse(&args(&["--list"])), Ok((vec![], true)));
        assert!(parse(&args(&["--quick"])).is_err());
        assert_eq!(only(&[], false), None);
        assert_eq!(only(&args(&["scene.*", "image"]), false).as_deref(), Some("scene.* image"));
        assert_eq!(only(&args(&["image"]), true).as_deref(), Some("--list"));
    }
}
