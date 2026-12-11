use crate::manifest::{Dependency, RegistryConfig};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl SemVer {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim().trim_start_matches('^');
        let mut parts = trimmed.split('.');
        let major = parts
            .next()
            .and_then(|p| p.parse::<u64>().ok())
            .ok_or_else(|| format!("Invalid semver major in '{}'", raw))?;
        let minor = parts
            .next()
            .and_then(|p| p.parse::<u64>().ok())
            .ok_or_else(|| format!("Invalid semver minor in '{}'", raw))?;
        let patch = parts
            .next()
            .and_then(|p| p.parse::<u64>().ok())
            .ok_or_else(|| format!("Invalid semver patch in '{}'", raw))?;
        if parts.next().is_some() {
            return Err(format!("Invalid semver '{}'", raw));
        }
        Ok(Self {
            major,
            minor,
            patch,
        })
    }

    pub fn satisfies_caret(&self, req: SemVer) -> bool {
        if *self < req {
            return false;
        }
        if req.major > 0 {
            self.major == req.major
        } else {
            self.major == 0 && self.minor == req.minor
        }
    }
}

pub fn resolve_dependency_graph(
    root_deps: &[(&str, &str)],
    edges: &BTreeMap<(&str, &str), Vec<(&str, &str)>>,
    available: &BTreeMap<&str, Vec<&str>>,
) -> Result<BTreeMap<String, String>, String> {
    let mut constraints: BTreeMap<String, Vec<SemVer>> = BTreeMap::new();
    let mut queue: VecDeque<(String, String)> = VecDeque::new();
    for (name, req) in root_deps {
        queue.push_back(((*name).to_string(), (*req).to_string()));
    }

    let mut selected: BTreeMap<String, String> = BTreeMap::new();

    while let Some((name, req_str)) = queue.pop_front() {
        let req = SemVer::parse(&req_str)?;
        constraints.entry(name.clone()).or_default().push(req);

        let candidates = available
            .get(name.as_str())
            .ok_or_else(|| format!("Package '{}' not found in registry", name))?;

        let mut parsed_candidates: Vec<(SemVer, &str)> = Vec::new();
        for &cand_str in candidates {
            parsed_candidates.push((SemVer::parse(cand_str)?, cand_str));
        }
        parsed_candidates.sort_by_key(|a| std::cmp::Reverse(a.0));

        let reqs = &constraints[&name];
        let chosen = parsed_candidates
            .into_iter()
            .find(|(ver, _)| reqs.iter().all(|r| ver.satisfies_caret(*r)))
            .ok_or_else(|| format!("Version conflict for package '{}'", name))?;

        let changed = selected.get(&name).map(|v| v.as_str()) != Some(chosen.1);
        if changed {
            selected.insert(name.clone(), chosen.1.to_string());
            if let Some(next_deps) = edges.get(&(name.as_str(), chosen.1)) {
                for (dep_name, dep_req) in next_deps {
                    queue.push_back(((*dep_name).to_string(), (*dep_req).to_string()));
                }
            }
        }
    }

    Ok(selected)
}

pub fn resolve_with_cache(
    deps: &HashMap<String, Dependency>,
    registry: &RegistryConfig,
    cache_dir: &Path,
    offline: bool,
) -> Result<Vec<String>, String> {
    let mut resolved = Vec::new();
    let mut names: Vec<&String> = deps.keys().collect();
    names.sort();

    for name in names {
        if let Dependency::Version(version) = &deps[name] {
            let cached = cache_dir.join(format!("{}-{}.izpkg", name, version));
            if cached.exists() {
                resolved.push(cached.to_string_lossy().into_owned());
            } else if offline {
                return Err(format!(
                    "Package {}@{} not found in offline cache",
                    name, version
                ));
            } else {
                resolved.push(fetch_package(name, version, registry)?);
            }
        }
    }
    Ok(resolved)
}

pub fn resolve_dependencies(
    deps: &std::collections::HashMap<String, Dependency>,
) -> Result<(), String> {
    resolve_dependencies_with_registry(deps, &RegistryConfig::default()).map(|_| ())
}

pub fn resolve_dependencies_with_registry(
    deps: &std::collections::HashMap<String, Dependency>,
    registry: &RegistryConfig,
) -> Result<Vec<String>, String> {
    let mut resolved_downloads = Vec::new();
    for (name, dep) in deps {
        match dep {
            Dependency::Version(v) => {
                println!(
                    "Resolving {} v{} via public registry index {}...",
                    name, v, registry.index
                );
                let url = fetch_package(name, v, registry)?;
                resolved_downloads.push(url);
            }
            Dependency::Path(p) => {
                println!("Resolving {} via local path {}...", name, p);
            }
        }
    }
    Ok(resolved_downloads)
}

pub fn fetch_package(
    name: &str,
    version: &str,
    registry: &RegistryConfig,
) -> Result<String, String> {
    let download_url = build_download_url(&registry.download, name, version);
    println!(
        "Fetching {}@{} from public registry via {}",
        name, version, download_url
    );
    Ok(download_url)
}

pub fn build_download_url(download_base: &str, name: &str, version: &str) -> String {
    let base = download_base.trim_end_matches('/');
    format!("{}/{}/{}", base, name, version)
}

#[cfg(test)]
mod tests {
    use super::{build_download_url, resolve_dependencies_with_registry};
    use crate::manifest::{Dependency, RegistryConfig};
    use std::collections::HashMap;

    #[test]
    fn build_download_url_normalizes_trailing_slash() {
        let url = build_download_url("https://registry.izel.dev/crates/", "std", "1.0.0");
        assert_eq!(url, "https://registry.izel.dev/crates/std/1.0.0");
    }

    #[test]
    fn resolve_dependencies_uses_public_registry_for_versions() {
        let mut deps = HashMap::new();
        deps.insert("std".to_string(), Dependency::Version("1.0.0".to_string()));
        deps.insert(
            "core".to_string(),
            Dependency::Path("{ path = \"../core\" }".to_string()),
        );

        let registry = RegistryConfig {
            index: "https://registry.izel.dev/index".to_string(),
            api: "https://registry.izel.dev/api/v1".to_string(),
            download: "https://registry.izel.dev/crates".to_string(),
        };

        let resolved = resolve_dependencies_with_registry(&deps, &registry)
            .expect("resolution should succeed");
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0], "https://registry.izel.dev/crates/std/1.0.0");
    }
}
