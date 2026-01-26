use std::process;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Failed to run git command")]
    Command {
        #[source]
        source: std::io::Error,
    },

    #[error("Could not parse git remote URL: {url}")]
    InvalidRemoteUrl { url: String },

    #[error("No git remote 'origin' configured")]
    NoRemote,
}

pub fn get_repo_name() -> Result<String, Error> {
    let output = process::Command::new("git")
        .args(["remote", "get-url", "origin"])
        .output()
        .map_err(|source| Error::Command { source })?;

    if !output.status.success() {
        return Err(Error::NoRemote);
    }

    let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    parse_repo_from_url(&url)
}

fn parse_repo_from_url(url: &str) -> Result<String, Error> {
    let repo = if url.starts_with("git@") {
        let parts: Vec<&str> = url.split(':').collect();
        let Some(path) = parts.get(1) else {
            return Err(Error::InvalidRemoteUrl {
                url: url.to_string(),
            });
        };
        path.trim_end_matches(".git")
    } else if url.starts_with("https://") || url.starts_with("http://") {
        let without_protocol = url
            .trim_start_matches("https://")
            .trim_start_matches("http://");
        let parts: Vec<&str> = without_protocol.splitn(2, '/').collect();
        let Some(path) = parts.get(1) else {
            return Err(Error::InvalidRemoteUrl {
                url: url.to_string(),
            });
        };
        path.trim_end_matches(".git")
    } else {
        return Err(Error::InvalidRemoteUrl {
            url: url.to_string(),
        });
    };

    if !repo.contains('/') {
        return Err(Error::InvalidRemoteUrl {
            url: url.to_string(),
        });
    }

    Ok(repo.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_https_url() {
        let url = "https://codeberg.org/jruz/woodpecker-settings.git";
        assert_eq!(
            parse_repo_from_url(url).ok(),
            Some("jruz/woodpecker-settings".to_string())
        );
    }

    #[test]
    fn parse_https_url_without_git_suffix() {
        let url = "https://github.com/owner/repo";
        assert_eq!(
            parse_repo_from_url(url).ok(),
            Some("owner/repo".to_string())
        );
    }

    #[test]
    fn parse_ssh_url() {
        let url = "git@github.com:owner/repo.git";
        assert_eq!(
            parse_repo_from_url(url).ok(),
            Some("owner/repo".to_string())
        );
    }
}
