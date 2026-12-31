//! A forest with its wolves, for whatever is done with many.

use crate::ayaz_house::{AyazDiary, does, house};
use ayaz_runtime::{AyazRefusal, AyazRuntime};

/// Where everybody is at home.
pub const HOME: &str = "@a.@b";

/// A forest with its wolves, and these scripts.
pub fn forest(scripts: &str) -> Result<(AyazRuntime, AyazDiary), AyazRefusal> {
    // What nobody needs is a mistake, so a page gets only what its scripts speak of.
    let known = [
        ("weak", "const Number weak 20\n"),
        ("short", "const Time short 1.second\n"),
        ("hunter", "def Hunter hunter\n"),
    ];
    let known = known.into_iter().filter(|(name, _)| scripts.contains(name));
    let scripts: String = known.map(|(_, line)| line).chain([scripts]).collect();
    let page = format!("package {HOME}\n{}{scripts}", include_str!("../forest.ayaz"));
    let (mut runtime, diary) = house(&[("a/b/A.ayaz", &page)]);
    does(&mut runtime, &diary, HOME, &["Wolf.howl"])?;
    Ok((runtime, diary))
}

/// A script with one line in its `work`, or more of them.
pub fn script(name: &str, trigger: &str, work: &[&str]) -> String {
    let work: String = work.iter().map(|line| format!("      {line}\n")).collect();
    format!(
        "script {name}\n   trigger\n      {trigger}\n   end trigger\n   work\n{work}   end work\n\
         end script\n"
    )
}

/// The names of whoever did something, in their order.
pub fn who(diary: &AyazDiary) -> Vec<String> {
    let all = diary.take().into_iter();
    all.filter_map(|line| Some(line.split_once("Wolf.howl: ")?.1.to_string())).collect()
}
