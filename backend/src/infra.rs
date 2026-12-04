pub mod fs_setup;
pub mod github;
pub mod http;
pub mod install;
pub mod lock;
pub mod paths;
pub mod process;
pub mod state_store;

#[cfg(test)]
mod tests_http;
#[cfg(test)]
mod tests_install;
#[cfg(test)]
mod tests_process;
#[cfg(test)]
mod tests_workspace;
