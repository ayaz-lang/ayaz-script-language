use crate::{AyazDeclaration, AyazModel, AyazSymbolId};

/// How people call somebody. A program says where it is at home, and a person does not: he sits
/// in front of the whole project. So he may say the short name as long as there is only one, and
/// otherwise he is asked which one he means.
impl AyazModel {
    /// All things and types that a name may mean, short or as a whole address.
    ///
    /// ```
    /// use ayaz_analyzer::AyazReading;
    /// use ayaz_lexer::AyazVocabulary;
    ///
    /// let page = "\ntype Bow\n   event drawn\nend type\ndef Bow bow";
    /// let bow = |home: &str| format!("package {home}{page}");
    /// let (own, other) = (bow("@game.@home"), bow("@hunting.@home"));
    /// let files = [("game/home/A.ayaz", &own[..]), ("hunting/home/A.ayaz", &other[..])];
    /// let model = AyazReading::of(files, &AyazVocabulary::standard()).model;
    /// assert_eq!(model.meant_by("bow").len(), 2);
    /// let one = model.meant_by("@game.@home.bow");
    /// assert_eq!(model.called(one[0]), "@game.@home.bow");
    /// ```
    pub fn meant_by(&self, name: &str) -> Vec<AyazSymbolId> {
        if name.starts_with('@') {
            return self.at(name).into_iter().collect();
        }
        let named = self.symbols().filter(|(_, own)| own.name().text == name);
        let somebody = named.filter(|(_, own)| Self::is_somebody(&own.declaration));
        somebody.map(|(id, _)| id).collect()
    }

    /// The shortest name that means nobody else.
    pub fn called(&self, id: AyazSymbolId) -> String {
        let Some(own) = self.symbol(id) else { return String::new() };
        let name = &own.name().text;
        if self.meant_by(name).len() > 1 { own.address() } else { name.clone() }
    }

    /// Everything that was written with a `def` and is of this type, by way of whatever it extends.
    pub fn things_of(&self, kind: AyazSymbolId) -> Vec<AyazSymbolId> {
        let things = self.symbols().filter(|(_, own)| own.declaration.as_definition().is_some());
        let is_one = |own: Option<AyazSymbolId>| {
            own.is_some_and(|own| own == kind || self.line_of(own).contains(&kind))
        };
        things.filter(|(_, own)| is_one(own.own.kind)).map(|(id, _)| id).collect()
    }

    /// One can say something to a thing, and to a type about all its things. To the others not.
    fn is_somebody(declaration: &AyazDeclaration) -> bool {
        matches!(declaration, AyazDeclaration::Definition(_) | AyazDeclaration::Type(_))
    }
}
