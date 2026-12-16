fn main() -> std::process::ExitCode {
    reiwand_core::set_version(reiwand_ctl::VERSION);
    reiwand_core::message::install(reiwand_messages::CATALOGS);
    reiwand_ctl::main()
}
