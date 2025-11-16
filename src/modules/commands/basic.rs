
pub trait BasicCommand {
    fn execute(&self, args: Vec<String>);
    fn help(&self) -> String;
    fn subcommands(&self) -> Vec<Box<dyn BasicCommand>> {
        unimplemented!();
    }
}