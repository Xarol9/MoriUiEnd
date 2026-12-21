use super::error::DocumentLoadError;

/// Checks JSON container nesting while ignoring braces inside strings.
///
/// Syntax correctness is left to serde_json. This pass only enforces
/// a structural nesting limit before deserialization.
pub(super) fn check_json_depth(input: &[u8], max_depth: usize) -> Result<(), DocumentLoadError> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    for &byte in input {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }

            continue;
        }

        match byte {
            b'"' => in_string = true,
            b'{' | b'[' => {
                depth += 1;

                if depth > max_depth {
                    return Err(DocumentLoadError::JsonDepthExceeded { limit: max_depth });
                }
            }
            b'}' | b']' => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
    }

    Ok(())
}
