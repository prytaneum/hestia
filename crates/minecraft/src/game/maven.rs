pub(crate) struct Coordinate<'a> {
    pub group: &'a str,
    pub artifact: &'a str,
    pub version: &'a str,
    pub classifier: Option<&'a str>,
    pub extension: &'a str,
}

impl<'a> Coordinate<'a> {
    pub(crate) fn parse(name: &'a str) -> Option<Self> {
        let (name, extension) = name.split_once('@').unwrap_or((name, "jar"));
        let mut parts = name.split(':');
        let group = parts.next()?;
        let artifact = parts.next()?;
        let version = parts.next()?;
        let classifier = parts.next();
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            group,
            artifact,
            version,
            classifier,
            extension,
        })
    }

    pub(crate) fn path(&self) -> String {
        self.path_with(self.classifier)
    }

    pub(crate) fn path_with(&self, classifier: Option<&str>) -> String {
        let Self {
            group,
            artifact,
            version,
            extension,
            ..
        } = self;
        let file = match classifier {
            Some(classifier) => format!("{artifact}-{version}-{classifier}.{extension}"),
            None => format!("{artifact}-{version}.{extension}"),
        };
        format!("{}/{artifact}/{version}/{file}", group.replace('.', "/"))
    }
}
