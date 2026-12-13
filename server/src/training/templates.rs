//! Template layout theo split (port tu programService.js cu, du lieu thuan).

#[derive(Debug, Clone, Copy)]
pub struct Slot {
    pub muscle: &'static str,
    pub category: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct Template {
    pub label: &'static str,
    pub slots: &'static [Slot],
}

const fn s(muscle: &'static str) -> Slot {
    Slot {
        muscle,
        category: None,
    }
}
const fn sc(muscle: &'static str, category: &'static str) -> Slot {
    Slot {
        muscle,
        category: Some(category),
    }
}

pub const TEMPLATES_FULL_BODY: &[Template] = &[
    Template {
        label: "Full body A",
        slots: &[
            sc("quads", "compound"),
            sc("chest", "compound"),
            sc("back", "compound"),
            sc("hamstrings", "compound"),
            sc("shoulders", "isolation"),
            s("core"),
        ],
    },
    Template {
        label: "Full body B",
        slots: &[
            sc("hamstrings", "compound"),
            sc("shoulders", "compound"),
            sc("back", "compound"),
            sc("quads", "compound"),
            sc("chest", "isolation"),
            s("core"),
        ],
    },
    Template {
        label: "Full body C",
        slots: &[
            sc("glutes", "compound"),
            sc("chest", "compound"),
            sc("back", "compound"),
            sc("quads", "compound"),
            sc("triceps", "isolation"),
            sc("biceps", "isolation"),
        ],
    },
];

pub const TEMPLATES_UPPER_LOWER: &[Template] = &[
    Template {
        label: "Upper A",
        slots: &[
            sc("chest", "compound"),
            sc("back", "compound"),
            sc("shoulders", "compound"),
            s("back"),
            sc("shoulders", "isolation"),
            sc("triceps", "isolation"),
            sc("biceps", "isolation"),
        ],
    },
    Template {
        label: "Lower A",
        slots: &[
            sc("quads", "compound"),
            sc("hamstrings", "compound"),
            sc("glutes", "compound"),
            sc("quads", "isolation"),
            sc("calves", "isolation"),
            s("core"),
        ],
    },
    Template {
        label: "Upper B",
        slots: &[
            sc("chest", "compound"),
            sc("back", "compound"),
            sc("shoulders", "compound"),
            sc("chest", "isolation"),
            sc("back", "isolation"),
            sc("triceps", "isolation"),
            sc("biceps", "isolation"),
        ],
    },
    Template {
        label: "Lower B",
        slots: &[
            sc("hamstrings", "compound"),
            sc("quads", "compound"),
            sc("glutes", "compound"),
            sc("hamstrings", "isolation"),
            sc("calves", "isolation"),
            s("core"),
        ],
    },
];

pub const TEMPLATES_PPL: &[Template] = &[
    Template {
        label: "Push A",
        slots: &[
            sc("chest", "compound"),
            sc("shoulders", "compound"),
            sc("chest", "compound"),
            sc("shoulders", "isolation"),
            sc("triceps", "isolation"),
            sc("triceps", "isolation"),
        ],
    },
    Template {
        label: "Pull A",
        slots: &[
            sc("back", "compound"),
            sc("back", "compound"),
            s("back"),
            sc("biceps", "isolation"),
            sc("biceps", "isolation"),
            s("core"),
        ],
    },
    Template {
        label: "Legs A",
        slots: &[
            sc("quads", "compound"),
            sc("hamstrings", "compound"),
            sc("glutes", "compound"),
            sc("quads", "isolation"),
            sc("calves", "isolation"),
            s("core"),
        ],
    },
    Template {
        label: "Push B",
        slots: &[
            sc("shoulders", "compound"),
            sc("chest", "compound"),
            sc("chest", "isolation"),
            sc("shoulders", "isolation"),
            sc("triceps", "isolation"),
            sc("triceps", "isolation"),
        ],
    },
    Template {
        label: "Pull B",
        slots: &[
            sc("back", "compound"),
            sc("back", "compound"),
            sc("back", "isolation"),
            sc("biceps", "isolation"),
            sc("biceps", "isolation"),
            s("core"),
        ],
    },
    Template {
        label: "Legs B",
        slots: &[
            sc("hamstrings", "compound"),
            sc("quads", "compound"),
            sc("glutes", "compound"),
            sc("hamstrings", "isolation"),
            sc("calves", "isolation"),
            s("core"),
        ],
    },
];

pub fn templates_for(split: &str) -> &'static [Template] {
    match split {
        "upper_lower" => TEMPLATES_UPPER_LOWER,
        "ppl" => TEMPLATES_PPL,
        _ => TEMPLATES_FULL_BODY,
    }
}
