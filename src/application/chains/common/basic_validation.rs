use crate::application::chains::ValidationError;

pub trait BasicHandler {
    fn execute<F>(&self, is_valid: F, error: ValidationError) -> Result<(), ValidationError>
    where
        F: Fn() -> bool,
    {
        if !is_valid() {
            return Err(error);
        }

        Ok(())
    }
}
