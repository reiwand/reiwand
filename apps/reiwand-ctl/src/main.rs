fn main() -> std::process::ExitCode {
    reiwand_core::message::install(reiwand_messages::CATALOGS);
    reiwand_ctl::main()
}
