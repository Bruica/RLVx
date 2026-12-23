// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
//! Classic `@behaviour:option=param` parser and OwnerSay intake.

use crate::types::{Command, ParamType};

/// Split an OwnerSay payload into command strings.
///
/// Firestorm requires a leading `@`, length greater than 3, lowercases the
/// payload, and splits on commas without trimming tokens.
pub fn split_ownersay(message: &str) -> Vec<String> {
    if message.len() <= 3 || !message.starts_with('@') {
        return Vec::new();
    }
    message[1..]
        .to_ascii_lowercase()
        .split(',')
        .filter(|part| !part.is_empty())
        .map(|part| part.to_string())
        .collect()
}

/// Parse one command body. The leading `@` is optional here.
pub fn parse_command(input: &str) -> Result<Command, crate::types::CmdRet> {
    let mut text = input.to_string();
    if let Some(stripped) = text.strip_prefix('@') {
        text = stripped.to_string();
    }
    text = text.to_ascii_lowercase();

    let idx_param = text.find('=');
    let idx_option = match idx_param {
        Some(param) if param > 0 => text.find(':').filter(|opt| *opt < param),
        _ => None,
    };

    if idx_option == Some(0) || idx_param == Some(0) {
        return Err(crate::types::CmdRet::FailedSyntax);
    }

    let behaviour_end = idx_option.or(idx_param).unwrap_or(text.len());
    let behaviour = text[..behaviour_end].to_string();
    if behaviour.is_empty() {
        return Err(crate::types::CmdRet::FailedSyntax);
    }

    let mut option = String::new();
    let mut param = String::new();

    if idx_param.is_none() || idx_param == Some(text.len() - 1) {
        // Firestorm accepts @clear with no '=', and @clear= with an empty param.
        if behaviour == "clear" {
            if let Some(eq) = idx_param {
                param = text[eq + 1..].to_string();
            }
            return Ok(Command {
                raw: format_raw(&behaviour, &option, &param, true),
                behaviour,
                option,
                param,
                param_type: ParamType::Clear,
                strict: false,
            });
        }
        return Err(crate::types::CmdRet::FailedSyntax);
    }

    let eq = idx_param.unwrap();
    if let Some(opt) = idx_option {
        if opt + 1 != eq {
            option = text[opt + 1..eq].to_string();
        }
    }
    param = text[eq + 1..].to_string();

    let param_type = if param == "n" || param == "add" {
        ParamType::Add
    } else if param == "y" || param == "rem" {
        ParamType::Remove
    } else if behaviour == "clear" {
        ParamType::Clear
    } else if param == "force" {
        ParamType::Force
    } else if param.parse::<i32>().is_ok() {
        ParamType::Reply
    } else {
        return Err(crate::types::CmdRet::FailedSyntax);
    };

    let strict = behaviour.ends_with("_sec");
    Ok(Command {
        raw: format_raw(&behaviour, &option, &param, false),
        behaviour,
        option,
        param,
        param_type,
        strict,
    })
}

fn format_raw(behaviour: &str, option: &str, param: &str, clear: bool) -> String {
    if clear && param.is_empty() && option.is_empty() {
        return behaviour.to_string();
    }
    if option.is_empty() {
        if param.is_empty() {
            behaviour.to_string()
        } else {
            format!("{behaviour}={param}")
        }
    } else if param.is_empty() {
        format!("{behaviour}:{option}")
    } else {
        format!("{behaviour}:{option}={param}")
    }
}

pub fn is_valid_reply_channel(channel: i32, loopback: bool) -> bool {
    channel > if loopback { -1 } else { 0 } && channel != crate::types::DEBUG_CHANNEL
}
