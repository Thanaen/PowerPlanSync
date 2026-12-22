use crate::{
    coordinator::PowerPort,
    domain::*,
    presentation::{BALANCED, HIGH_PERFORMANCE, ULTIMATE_PERFORMANCE},
};

pub enum RuntimePower {
    Live,
    Demo { active: PlanId },
}
impl RuntimePower {
    pub fn new(demo: bool) -> Self {
        if demo {
            Self::Demo { active: BALANCED }
        } else {
            Self::Live
        }
    }
}
impl PowerPort for RuntimePower {
    fn active_plan(&mut self) -> Result<PlanId, Error> {
        match self {
            Self::Demo { active } => Ok(*active),
            Self::Live => crate::windows::power::active_plan()
                .map(|id| PlanId(id.as_guid().to_u128()))
                .map_err(|e| Error::Power(e.to_string())),
        }
    }
    fn set_active_plan(&mut self, plan: PlanId) -> Result<(), Error> {
        match self {
            Self::Demo { active } => {
                *active = plan;
                Ok(())
            }
            Self::Live => crate::windows::power::set_active_plan(
                crate::windows::power::PlanId::from_guid(windows::core::GUID::from_u128(plan.0)),
            )
            .map(|_| ())
            .map_err(|e| Error::Power(e.to_string())),
        }
    }
    fn plans(&mut self) -> Result<Vec<PowerPlan>, Error> {
        match self {
            Self::Demo { .. } => Ok(vec![
                PowerPlan {
                    id: BALANCED,
                    name: "Équilibré (simulation)".into(),
                },
                PowerPlan {
                    id: HIGH_PERFORMANCE,
                    name: "Haute performance (simulation)".into(),
                },
                PowerPlan {
                    id: ULTIMATE_PERFORMANCE,
                    name: "Performances optimales (simulation)".into(),
                },
            ]),
            Self::Live => crate::windows::power::enumerate_plans()
                .map(|plans| {
                    plans
                        .into_iter()
                        .map(|p| PowerPlan {
                            id: PlanId(p.id.as_guid().to_u128()),
                            name: p.name,
                        })
                        .collect()
                })
                .map_err(|e| Error::Power(e.to_string())),
        }
    }
}
