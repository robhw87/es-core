use super::UtilityError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct Slugify(String);

impl Slugify {
    pub fn new(raw: &str) -> Result<Self, UtilityError> {
        let trimmed = raw.trim().to_lowercase();
        if trimmed.is_empty() {
            Err(UtilityError::SlugEmptyInput)
        } else {
            let sluggify = trimmed.replace(' ', "_");
            if !sluggify.chars().all(|c| c.is_alphanumeric() || c == '_') {
                Err(UtilityError::SlugFormat(format!("{:?}", raw)))
            } else {
                Ok(Self(sluggify))
            }
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slug() -> Result<(), Box<dyn std::error::Error>> {
        let expected = "test_slug";
        let test1 = Slugify::new("test slug")?;
        let test2 = Slugify::new(" test slug")?;
        let test3 = Slugify::new(" test slug ")?;
        let test4 = Slugify::new("  TEST slug ")?;
        assert_eq!(expected, test1.as_str());
        assert_eq!(expected, test2.as_str());
        assert_eq!(expected, test3.as_str());
        assert_eq!(expected, test4.as_str());
        Ok(())
    }
}
