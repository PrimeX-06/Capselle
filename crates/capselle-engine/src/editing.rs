//! Validated editor operations shared by the settings window and configuration tools.
use crate::{Diagnostic, Severity, analyze};
use capselle_model::{Action, Binding, Chord, EditHistory, Profile, scan_code};

/// Select the shortest, simplest route for a compact binding editor.
pub fn primary_binding<'a>(profile: &'a Profile, action: &str) -> Option<&'a Binding> {
    profile
        .layers
        .iter()
        .flat_map(|layer| &layer.bindings)
        .filter(|binding| {
            binding.enabled && matches!(&binding.action, Action::Builtin { id } if id == action)
        })
        .min_by_key(|binding| {
            (
                binding.trigger.len(),
                binding
                    .trigger
                    .iter()
                    .map(|chord| chord.modifiers.len())
                    .sum::<usize>(),
            )
        })
}

/// Keep an invalid draft separate from the active, persisted profile.
pub fn replace_recorded_chord(
    profile: &Profile,
    binding_id: &str,
    chord: Chord,
) -> Result<Profile, String> {
    if scan_code(&chord.key).is_none() {
        return Err("无法识别这个物理按键".into());
    }
    let mut draft = profile.clone();
    if binding_id == "caps-key" {
        draft.caps.physical_key = chord.key;
        draft.caps.modifiers = chord.modifiers;
    } else {
        let binding = draft
            .binding_mut(binding_id)
            .ok_or_else(|| "找不到这条键位绑定".to_string())?;
        binding.enabled = true;
        if let Some(last) = binding.trigger.last_mut() {
            *last = chord;
        } else {
            binding.trigger.push(chord);
        }
    }
    Ok(draft)
}

/// Only a valid, effective change derives a built-in profile into a custom one.
pub fn commit_profile_edit(
    history: &mut EditHistory,
    candidate: Profile,
) -> Result<bool, Vec<Diagnostic>> {
    let diagnostics = analyze(&candidate);
    if diagnostics
        .iter()
        .any(|item| item.severity == Severity::Error)
    {
        return Err(diagnostics);
    }
    Ok(history.apply(|profile| *profile = candidate))
}

/// Clear all routes to an action, including hidden sequence and modifier aliases.
pub fn clear_action_shortcuts(profile: &Profile, action: &str) -> Result<Profile, String> {
    let mut candidate = profile.clone();
    let mut found = false;
    for binding in candidate
        .layers
        .iter_mut()
        .flat_map(|layer| &mut layer.bindings)
    {
        if matches!(&binding.action, Action::Builtin { id } if id == action) {
            binding.enabled = false;
            found = true;
        }
    }
    if found {
        Ok(candidate)
    } else {
        Err("找不到这个动作的快捷键".into())
    }
}

/// An unassigned row keeps a dormant binding so the recorder can assign it again.
pub fn editable_binding<'a>(profile: &'a Profile, action: &str) -> Option<&'a Binding> {
    primary_binding(profile, action).or_else(|| {
        profile
            .layers
            .iter()
            .flat_map(|layer| &layer.bindings)
            .filter(|binding| matches!(&binding.action, Action::Builtin { id } if id == action))
            .min_by_key(|binding| {
                (
                    binding.trigger.len(),
                    binding
                        .trigger
                        .iter()
                        .map(|chord| chord.modifiers.len())
                        .sum::<usize>(),
                )
            })
    })
}
