
use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;
use crate::vll::line_part::LinePart;

pub fn is_varname(part: LinePart) -> Result<(), VError> {
    if !part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", part.next));
    }
    return Ok(())
}
