//! `workbench project init`, `workbench project link`, `workbench project validate`,
//! `workbench project doctor`, and the `scripts/bootstrap` script `project init` creates.

mod support;

#[path = "project/bootstrap.rs"]
mod bootstrap;
#[path = "project/doctor.rs"]
mod doctor;
#[path = "project/fixtures.rs"]
mod fixtures;
#[path = "project/init.rs"]
mod init;
#[path = "project/init_consumer.rs"]
mod init_consumer;
#[path = "project/init_files.rs"]
mod init_files;
#[path = "project/init_site.rs"]
mod init_site;
#[path = "project/init_unmergeable.rs"]
mod init_unmergeable;
#[path = "project/link.rs"]
mod link;
#[path = "project/nested.rs"]
mod nested;
#[path = "project/validate.rs"]
mod validate;
