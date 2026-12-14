use crate::contracts::{Error, Result};
use crate::dnd2024::{Ability, Check, Profile, Skill, Training};
use serde::{Deserialize, Serialize};
use tauri::WebviewWindow;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum Target {
    Ability,
    Skill {
        skill: Skill,
    },
    Save,
    Tool {
        proficient: bool,
        skill: Option<Skill>,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    ability: Ability,
    target: Target,
    dc: u16,
    adjustment: i16,
    exhaustion: u8,
    advantage: bool,
    disadvantage: bool,
    variable: bool,
    #[serde(default)]
    conditional_distribution: bool,
    physical_bonus: Option<i16>,
    physical_roll: Option<u8>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    ability_modifier: i32,
    training_bonus: i32,
    adjustment: i32,
    exhaustion_penalty: i32,
    physical_bonus: Option<i16>,
    total: i32,
    threshold: i32,
    probability: Option<f64>,
    final_result: Option<i32>,
    success: Option<bool>,
}

fn evaluate(profile: &Profile, level: Option<i32>, request: &Request) -> Result<Outcome> {
    if request.dc == 0
        || request.exhaustion > 5
        || request
            .physical_roll
            .is_some_and(|roll| !(1..=20).contains(&roll))
    {
        return Err(Error::invalid(
            "DD, épuisement ou résultat physique hors limites.",
        ));
    }
    let derived = profile.derived(level);
    let skill_check = |skill: &Skill| profile.skills.get(skill);
    let (check, tool) = match &request.target {
        Target::Ability => (None, false),
        Target::Skill { skill } => (skill_check(skill), false),
        Target::Save => (profile.saves.get(&request.ability), false),
        Target::Tool { proficient, skill } => (skill.as_ref().and_then(skill_check), *proficient),
    };
    let trained = matches!(
        check.and_then(|c| c.training),
        Some(Training::Proficient | Training::Expertise)
    );
    let explicit = check
        .and_then(|c| c.explicit_bonus)
        .filter(|_| !matches!(request.target, Target::Tool { .. }));
    let ability_modifier = if explicit.is_some() {
        0
    } else {
        i32::from(
            *derived
                .modifiers
                .get(&request.ability)
                .ok_or_else(|| Error::invalid("Renseignez le score de la caractéristique."))?,
        )
    };
    let training = check
        .and_then(|c: &Check| c.training)
        .unwrap_or(Training::None);
    let training_bonus = if let Some(bonus) = explicit {
        i32::from(bonus)
    } else if tool || !matches!(training, Training::None) {
        let proficiency = i32::from(
            derived
                .proficiency
                .ok_or_else(|| Error::invalid("Bonus de maîtrise non renseigné."))?,
        );
        match training {
            Training::Expertise => 2 * proficiency,
            Training::Proficient => proficiency,
            _ if tool => proficiency,
            Training::Half => proficiency / 2,
            Training::None => 0,
        }
    } else {
        0
    };
    let adjustment = i32::from(request.adjustment)
        + if explicit.is_some() {
            0
        } else {
            check.and_then(|c| c.adjustment).map_or(0, i32::from)
        };
    let exhaustion_penalty = -2 * i32::from(request.exhaustion);
    let total = ability_modifier
        + training_bonus
        + adjustment
        + exhaustion_penalty
        + request.physical_bonus.map_or(0, i32::from);
    let threshold = i32::from(request.dc) - total;
    let pending = request.variable && request.physical_bonus.is_none();
    let p = (f64::from(21 - threshold) / 20.0).clamp(0.0, 1.0);
    let probability = (!pending && !request.conditional_distribution).then_some(
        match (request.advantage || (tool && trained), request.disadvantage) {
            (true, false) => 1.0 - (1.0 - p).powi(2),
            (false, true) => p.powi(2),
            _ => p,
        },
    );
    let final_result = request
        .physical_roll
        .filter(|_| !pending)
        .map(|roll| i32::from(roll) + total);
    Ok(Outcome {
        ability_modifier,
        training_bonus,
        adjustment,
        exhaustion_penalty,
        physical_bonus: request.physical_bonus,
        total,
        threshold,
        probability,
        final_result,
        success: final_result.map(|result| result >= i32::from(request.dc)),
    })
}

#[tauri::command]
pub fn dnd_check(
    window: WebviewWindow,
    profile: Profile,
    level: Option<i32>,
    request: Request,
) -> Result<Outcome> {
    crate::contracts::gm(&window)?;
    profile.validate()?;
    evaluate(&profile, level, &request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn thresholds_and_variable_bounds() {
        let profile = serde_json::from_value(
            json!({"abilities":{"strength":17},"skills":{"athletics":{"training":"expertise"}}}),
        )
        .unwrap();
        let mut req:Request=serde_json::from_value(json!({"ability":"strength","target":{"kind":"ability"},"dc":10,"adjustment":0,"exhaustion":0,"advantage":false,"disadvantage":false,"variable":false})).unwrap();
        assert_eq!(evaluate(&profile, Some(1), &req).unwrap().threshold, 7);
        req.target = Target::Skill {
            skill: Skill::Athletics,
        };
        assert_eq!(evaluate(&profile, Some(1), &req).unwrap().threshold, 3);
        req.dc = 18;
        req.advantage = true;
        assert_eq!(
            evaluate(&profile, Some(1), &req).unwrap().probability,
            Some(0.75)
        );
        req.disadvantage = true;
        assert_eq!(
            evaluate(&profile, Some(1), &req).unwrap().probability,
            Some(0.5)
        );
        req.variable = true;
        assert_eq!(evaluate(&profile, Some(1), &req).unwrap().probability, None);
        req.physical_bonus = Some(4);
        req.exhaustion = 2;
        req.physical_roll = Some(11);
        assert_eq!(
            evaluate(&profile, Some(1), &req).unwrap().success,
            Some(true)
        );
    }
}
