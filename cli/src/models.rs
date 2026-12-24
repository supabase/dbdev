use crate::util;

use anyhow::Context;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

pub struct ControlFileRef {
    pub filename: String,
    pub contents: String,
}

#[derive(Debug)]
pub struct Metadata {
    pub extension_name: String,
    pub default_version: String,
    pub comment: Option<String>,
    pub schema: Option<String>,
    pub relocatable: bool,
    pub requires: Vec<String>,
}

impl Metadata {
    fn from_control_file_ref(control_file_ref: &ControlFileRef) -> anyhow::Result<Self> {
        Ok(Self {
            extension_name: control_file_ref.extension_name()?.clone(),
            default_version: control_file_ref.default_version()?.clone(),
            comment: control_file_ref.comment()?.clone(),
            relocatable: control_file_ref.relocatable()?,
            requires: control_file_ref.requires()?.clone(),
            schema: control_file_ref.schema()?.clone(),
        })
    }
}

#[derive(Debug)]
pub struct InstallFile {
    pub filename: String,
    pub version: String,
    pub body: String,
}

#[derive(Debug)]
pub struct UpgradeFile {
    pub filename: String,
    pub from_version: String,
    pub to_version: String,
    pub body: String,
}

#[derive(Debug)]
pub struct ReadmeFile {
    pub body: String,
}

impl ReadmeFile {
    pub(crate) fn from_path(path: &Path) -> anyhow::Result<ReadmeFile> {
        let file_name = path
            .file_name()
            .and_then(OsStr::to_str)
            .context("Failed to read file name")?;
        let body =
            fs::read_to_string(path).context(format!("Failed to read file {}", &file_name))?;
        Ok(ReadmeFile { body })
    }

    pub(crate) fn body(&self) -> &str {
        &self.body
    }
}

#[derive(sqlx::FromRow)]
pub(crate) struct ExtensionVersion {
    pub(crate) version: String,
}

#[derive(sqlx::FromRow, PartialEq, Eq, Hash)]
pub(crate) struct UpdatePath {
    pub(crate) source: String,
    pub(crate) target: String,
}

#[derive(Debug)]
pub struct Payload {
    pub metadata: Metadata,
    pub install_files: Vec<InstallFile>,
    pub upgrade_files: Vec<UpgradeFile>,
    pub readme_file: Option<ReadmeFile>,
}

impl Payload {
    pub fn from_path(path: &Path) -> anyhow::Result<Self> {
        // Install from Path
        let abs_path = match fs::canonicalize(path) {
            Ok(abs_path) => abs_path,
            Err(e) => {
                return Err(anyhow::anyhow!("Error: {:?}", e));
            }
        };

        if !abs_path.is_dir() {
            return Err(anyhow::anyhow!("Error: *path* is not a directory"));
        }

        let mut control_files = vec![];
        let mut sql_files = vec![];
        let mut readme_file: Option<PathBuf> = None;

        for entry in fs::read_dir(&abs_path).unwrap() {
            match entry {
                Ok(dir_entry) => {
                    let entry_path = dir_entry.path();
                    if entry_path.is_dir() {
                        continue;
                    }
                    if let Some("README.md") = entry_path.file_name().and_then(OsStr::to_str) {
                        readme_file = Some(entry_path);
                        continue;
                    }
                    let extension: Option<&str> = entry_path.extension().and_then(OsStr::to_str);
                    match extension {
                        Some("control") => control_files.push(entry_path),
                        Some("sql") => sql_files.push(entry_path),
                        _ => continue,
                    }
                }
                Err(_) => continue,
            }
        }

        let readme_file = readme_file
            .map(|path| ReadmeFile::from_path(&path))
            .transpose()?;

        // /User/<abridge>/some_ext/some_ext.control
        let control_file_path = match control_files.len() {
            0 => return Err(anyhow::anyhow!("no control file detected")),
            1 => control_files
                .pop()
                .context("failed to reference control file")?,
            _ => return Err(anyhow::anyhow!("multiple control files detected")),
        };

        // some_ext
        let control_file = ControlFileRef::from_pathbuf(&control_file_path)?;

        let extension_name = control_file.extension_name()?;

        if !util::is_valid_extension_name(&extension_name) {
            return Err(anyhow::anyhow!(
                "Invalid extension name detected: {}. It must begin with an alphabet, contain only alphanumeric characters or `_` and should be between 2 and 32 characters long.",
                extension_name
            ));
        }

        // TODO: follow the some_ext.control `directory` parameter allowing sql scripts to
        // be somewhere other than the repo root
        let mut install_files = vec![];
        let mut upgrade_files = vec![];

        for path in sql_files {
            let file_name = path.file_name().and_then(OsStr::to_str).unwrap();
            let parts: Vec<&str> = file_name
                .strip_suffix(".sql")
                .unwrap()
                .split("--")
                .collect();
            match &parts[..] {
                [file_ext_name, ver] => {
                    // Make sure the file's extension name matches the control file
                    if file_ext_name != &extension_name {
                        println!("Warning: file `{file_name}` will be skipped because its extension name(`{file_ext_name}`) doesn't match `{extension_name}`");
                        continue;
                    }
                    if !util::is_valid_version(ver) {
                        println!("Warning: file `{file_name}` will be skipped because its version (`{ver}`) is invalid. It should be have the format `major.minor.patch`.");
                        continue;
                    }

                    let ifile = InstallFile {
                        filename: file_name.to_string(),
                        version: ver.to_string(),
                        body: fs::read_to_string(&path)
                            .context(format!("Failed to read file {}", &file_name))?,
                    };
                    install_files.push(ifile);
                }
                [file_ext_name, from_ver, to_ver] => {
                    // Make sure the file's extension name matches the control file
                    if file_ext_name != &extension_name {
                        println!("Warning: file `{file_name}` will be skipped because its extension name(`{file_ext_name}`) doesn't match `{extension_name}`");
                        continue;
                    }
                    if !util::is_valid_version(from_ver) {
                        println!("Warning: file `{file_name}` will be skipped because its from version(`{from_ver}`) is invalid. It should be have the format `major.minor.patch`.");
                        continue;
                    }
                    if !util::is_valid_version(to_ver) {
                        println!("Warning: file `{file_name}` will be skipped because its from version(`{to_ver}`) is invalid. It should be have the format `major.minor.patch`.");
                        continue;
                    }

                    let ufile = UpgradeFile {
                        filename: file_name.to_string(),
                        from_version: from_ver.to_string(),
                        to_version: to_ver.to_string(),
                        body: fs::read_to_string(&path)
                            .context(format!("Failed to read file {}", &file_name))?,
                    };
                    upgrade_files.push(ufile);
                }
                _ => (),
            }
        }

        let payload = Payload {
            metadata: Metadata::from_control_file_ref(&control_file)?,
            install_files,
            upgrade_files,
            readme_file,
        };
        Ok(payload)
    }
}

impl ControlFileRef {
    fn from_pathbuf(path: &Path) -> anyhow::Result<Self> {
        let control_file_name = path
            .file_name()
            .and_then(OsStr::to_str)
            .context("failed to read control file name")?
            .to_string();

        let control_file_body = fs::read_to_string(path).context("failed to read control file")?;

        Ok(Self {
            filename: control_file_name,
            contents: control_file_body,
        })
    }

    // Name of the extension. Used in the `create extesnion <extension_name>`
    fn extension_name(&self) -> anyhow::Result<String> {
        self.filename
            .strip_suffix(".control")
            .context("failed to read extension name from control file")
            .map(str::to_string)
    }

    // A comment (any string) about the extension. The comment is applied when initially creating
    // an extension, but not during extension updates (since that might override user-added
    // comments). Alternatively, the extension's comment can be set by writing a COMMENT command
    // in the script file.
    fn comment(&self) -> anyhow::Result<Option<String>> {
        self.control_value("comment")
    }

    // A list of names of extensions that this extension depends on, for example requires = 'foo,
    // bar'. Those extensions must be installed before this one can be installed.
    fn requires(&self) -> anyhow::Result<Vec<String>> {
        Ok(self
            .control_value("requires")?
            .map(|value| value.split(',').map(|x| x.trim().to_string()).collect())
            .unwrap_or_default())
    }

    // The schema the extension wants to be installed in, if any
    fn schema(&self) -> anyhow::Result<Option<String>> {
        Ok(self
            .control_value("schema")?
            .map(|value| value.trim().to_string()))
    }

    fn relocatable(&self) -> anyhow::Result<bool> {
        Ok(self
            .control_value("relocatable")?
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(false))
    }

    fn default_version(&self) -> anyhow::Result<String> {
        self.control_value("default_version")?
            .context("`default_version` in control file is required")
    }

    fn control_value(&self, key: &str) -> anyhow::Result<Option<String>> {
        for line in self.contents.lines().map(str::trim_start) {
            let (name, rest) = line.split_at(
                line.find(|c: char| c == '=' || c.is_whitespace())
                    .unwrap_or(line.len()),
            );
            if name != key {
                continue;
            }
            let rest = rest.trim_start();
            let value = rest.strip_prefix('=').unwrap_or(rest).trim_start();
            if let Some(quoted) = value.strip_prefix('\'') {
                return Self::quoted_value(quoted).map(Some);
            }
            let value = value.split('#').next().unwrap_or_default().trim_end();
            anyhow::ensure!(
                Self::valid_unquoted(value),
                "invalid value for {key} in control file"
            );
            return Ok(Some(value.to_string()));
        }
        Ok(None)
    }

    // A comment starts only after the closing quote. A doubled quote
    // represents a literal apostrophe in a PostgreSQL control file.
    // PostgreSQL's guc-file.l accepts a single identifier, unquoted string,
    // integer or real. A qualified identifier (a.b) is only valid as a key.
    fn valid_unquoted(value: &str) -> bool {
        static TOKENS: std::sync::LazyLock<regex::RegexSet> = std::sync::LazyLock::new(|| {
            let start = r"[A-Za-z_\x80-\u{10FFFF}]";
            let id = format!(r"{start}[A-Za-z_0-9\x80-\u{{10FFFF}}]*");
            regex::RegexSet::new([
                format!(r"^{id}\.{id}$"),
                format!(r"^{start}[A-Za-z_0-9\x80-\u{{10FFFF}}:/.-]*$"),
                r"^[+-]?(?:[0-9]+|0x[0-9a-fA-F]+)[a-zA-Z]*$".to_owned(),
                r"^[+-]?[0-9]*\.[0-9]*(?:[Ee][+-]?[0-9]+)?$".to_owned(),
            ])
            .expect("valid GUC token patterns")
        });
        let matches = TOKENS.matches(value);
        matches.matched_any() && !matches.matched(0)
    }

    fn quoted_value(input: &str) -> anyhow::Result<String> {
        // Octal escapes represent bytes. Reject invalid UTF-8 and NUL rather
        // than publishing corrupted or silently truncated extension metadata.
        let mut value = Vec::new();
        let mut bytes = input.as_bytes().iter().copied().peekable();
        while let Some(byte) = bytes.next() {
            match byte {
                b'\'' if bytes.next_if_eq(&b'\'').is_some() => value.push(b'\''),
                b'\'' => {
                    let tail = bytes.find(|c| !c.is_ascii_whitespace());
                    anyhow::ensure!(
                        matches!(tail, None | Some(b'#')),
                        "unexpected text after quoted value"
                    );
                    anyhow::ensure!(!value.contains(&0), "NUL in control file value");
                    return String::from_utf8(value).context("invalid UTF-8 in control file value");
                }
                b'\\' => {
                    let escaped = bytes.next().context("incomplete escape in control file")?;
                    value.push(match escaped {
                        b'b' => 8,
                        b'f' => 12,
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        b'0'..=b'7' => {
                            let mut octet = escaped - b'0';
                            for _ in 0..2 {
                                let Some(digit) = bytes.next_if(|d| matches!(d, b'0'..=b'7'))
                                else {
                                    break;
                                };
                                octet = (octet << 3) | (digit - b'0');
                            }
                            octet
                        }
                        other => other,
                    });
                }
                _ => value.push(byte),
            }
        }
        anyhow::bail!("unterminated quote in control file")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn control(contents: &str) -> ControlFileRef {
        ControlFileRef {
            filename: "example.control".into(),
            contents: contents.into(),
        }
    }

    #[test]
    fn preserves_equals_signs_inside_quoted_comments() {
        let file = control("comment = 'Compare a=b and b=c'");
        assert_eq!(
            file.comment().unwrap().as_deref(),
            Some("Compare a=b and b=c")
        );
    }

    #[test]
    fn matches_exact_keys_with_leading_whitespace() {
        let file = control(
            "default_version_old = '0.1'\n  default_version='1.0'\n\tcomment = 'Example'\n  requires = 'a, b'\n  schema = 'public'\n  relocatable = false",
        );
        let metadata = Metadata::from_control_file_ref(&file).unwrap();
        assert_eq!(metadata.default_version, "1.0");
        assert_eq!(metadata.comment.as_deref(), Some("Example"));
        assert_eq!(metadata.requires, ["a", "b"]);
        assert_eq!(metadata.schema.as_deref(), Some("public"));
        assert!(!metadata.relocatable);
    }

    #[test]
    fn ignores_comments_only_outside_quoted_values() {
        let file =
            control("comment = 'It''s #1 = ok' # trailing 'quote'\nrelocatable = true # yes");
        assert_eq!(file.comment().unwrap().as_deref(), Some("It's #1 = ok"));
        assert!(file.relocatable().unwrap());
        assert_eq!(
            control(r"comment = 'it\'s'").comment().unwrap().as_deref(),
            Some("it's")
        );
    }

    #[test]
    fn distinguishes_empty_quoted_values_from_missing_values() {
        let file = control("comment = '' # blank");
        assert_eq!(file.comment().unwrap().as_deref(), Some(""));
        assert!(file.requires().unwrap().is_empty());
        assert!(!file.relocatable().unwrap());
        assert!(file.default_version().is_err());
    }

    #[test]
    fn decodes_quoted_escapes_as_bytes() {
        let file = control(r"comment = '世界\n\141\q\\file\303\251'");
        assert_eq!(file.comment().unwrap().as_deref(), Some("世界\naq\\fileé"));
        let escapes = control(r"comment = '\b\f\r\t\v'");
        assert_eq!(escapes.comment().unwrap().as_deref(), Some("\x08\x0c\r\tv"));
        assert!(control(r"comment = '\377'").comment().is_err());
        assert!(control(r"comment = '\400'").comment().is_err());
        assert!(control(r"comment = '\000'").comment().is_err());
    }

    #[test]
    fn accepts_optional_equals_and_single_unquoted_tokens() {
        let file = control("comment 'two words'\nrelocatable true\ndefault_version 2.4");
        assert_eq!(file.comment().unwrap().as_deref(), Some("two words"));
        assert!(file.relocatable().unwrap());
        assert_eq!(file.default_version().unwrap(), "2.4");
        for invalid in ["two words", "1.2.3", "abc.def", "a,b"] {
            assert!(control(&format!("comment = {invalid}")).comment().is_err());
        }
    }

    #[test]
    fn rejects_malformed_assignments() {
        assert!(control("comment = # missing").comment().is_err());
        assert!(control("comment wrong = 'value'").comment().is_err());
        assert!(control("comment = 'open").comment().is_err());
        assert!(control("comment = 'closed' extra").comment().is_err());

        assert!(control("comment = bad = value").comment().is_err());
    }
}
