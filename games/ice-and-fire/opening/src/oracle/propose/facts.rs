//! The measured facts of a plan at its horizon, and their JSON.

use ice_and_fire_engine::{answer_line, Bits, Command, State};

use super::dfs::{play_plan, Ctx, Objective};
use super::measures::{centre_steps, flank_steps, flanks_held, holes, voronoi};
use super::turns::toward_centre;

/// What a plan reaches at its horizon, the end of `me`'s last turn.
#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    /// Active cells.
    pub cells: i64,
    /// Active cells gained from the start.
    pub new_cells: i64,
    /// The mines built, each `[x, y, game_turn]`.
    pub mines: Vec<[u32; 3]>,
    /// The gold and the income at the start of the next turn.
    pub gold: i64,
    pub income: i64,
    /// The non-void cells nearer to `me`'s active land than to the enemy's
    /// (a tie counting half, rounded down), and their share of the non-void
    /// cells.
    pub voronoi: u32,
    pub voronoi_share: f64,
    pub holes: u32,
    pub flanks_held: u32,
    pub flank_steps: [Option<u32>; 2],
    pub centre_steps: u32,
    /// R10 held on every turn of the plan.
    pub toward_centre: bool,
    /// `me`'s land touches, orthogonally, the enemy's land of its own A
    /// plan: the no-contact assumption broke.
    pub contact: bool,
    /// The search ended without its node limit.
    pub proven: bool,
    pub nodes: u64,
    pub ms: u64,
}

/// A plan with its facts.
#[derive(Clone, Debug, PartialEq)]
pub struct Planned {
    /// The answer of each turn, as CodinGame reads it.
    pub plan: Vec<String>,
    pub facts: Facts,
}

/// One first turn, with the objectives whose best plans start with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    pub objectives: Vec<Objective>,
    /// The answer of the first turn (the commands of the position's game
    /// turn).
    pub turn: String,
    /// The plan and the facts of the first of the objectives.
    pub first: Planned,
    /// The plans and the facts of the others, when they differ in what
    /// follows.
    pub others: Vec<(Objective, Planned)>,
}

/// The proposals for a position.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposals {
    pub proposals: Vec<Proposal>,
    /// The objectives with no plan that satisfies its constraints (B's, when
    /// R10 and the centre's tolerance cannot be held within the limit).
    pub unsolved: Vec<Objective>,
    /// The enemy's own A plan (`me` frozen), which C and `contact` use.
    pub enemy: Planned,
}

/// The facts of `plan` from `start` for `ctx.me`, `theirs` being the land
/// the enemy ends with.
pub(super) fn facts_of(
    ctx: &Ctx,
    start: &State,
    plan: &[Vec<Command>],
    theirs: Bits,
    (proven, nodes, ms): (bool, u64, u64),
) -> Facts {
    let me = ctx.me;
    let first = start.game_turn();
    let mut s = start.clone();
    let mut toward = true;
    let mut mines = Vec::new();
    for (i, commands) in plan.iter().enumerate() {
        toward &= toward_centre(&s, me, commands);
        for c in commands {
            if let Command::BuildMine { x, y } = *c {
                mines.push([u32::from(x), u32::from(y), first + i as u32]);
            }
        }
        s = play_plan(&s, std::slice::from_ref(commands));
    }
    let active = s.active(me);
    let count = voronoi(ctx.valid, active, theirs) / 2;
    Facts {
        cells: i64::from(active.count()),
        new_cells: i64::from(active.count()) - i64::from(start.active(me).count()),
        mines,
        gold: s.gold(me),
        income: s.income(me),
        voronoi: count,
        voronoi_share: f64::from(count) / f64::from(ctx.valid.count()),
        holes: holes(&s, me),
        flanks_held: flanks_held(&s, me),
        flank_steps: flank_steps(&s, me),
        centre_steps: centre_steps(&s, me),
        toward_centre: toward,
        contact: !(active.neighbours() & theirs).is_empty(),
        proven,
        nodes,
        ms,
    }
}

pub(super) fn plan_lines(plan: &[Vec<Command>]) -> Vec<String> {
    plan.iter().map(|c| answer_line(c)).collect()
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn list<T>(items: &[T], one: impl Fn(&T) -> String) -> String {
    format!("[{}]", items.iter().map(one).collect::<Vec<_>>().join(","))
}

impl Facts {
    /// The facts as a JSON object.
    pub fn json(&self) -> String {
        let mines = list(&self.mines, |m| format!("[{},{},{}]", m[0], m[1], m[2]));
        let steps = list(&self.flank_steps, |s| {
            s.map_or("null".to_string(), |v| v.to_string())
        });
        format!(
            "{{\"cells\":{},\"new_cells\":{},\"mines\":{mines},\"gold\":{},\"income\":{},\
             \"voronoi\":{},\"voronoi_share\":{:.4},\"holes\":{},\"flanks_held\":{},\
             \"flank_steps\":{steps},\"centre_steps\":{},\"toward_centre\":{},\
             \"contact\":{},\"proven\":{},\"nodes\":{},\"ms\":{}}}",
            self.cells,
            self.new_cells,
            self.gold,
            self.income,
            self.voronoi,
            self.voronoi_share,
            self.holes,
            self.flanks_held,
            self.centre_steps,
            self.toward_centre,
            self.contact,
            self.proven,
            self.nodes,
            self.ms,
        )
    }
}

impl Planned {
    fn json(&self) -> String {
        format!(
            "\"plan\":{},\"facts\":{}",
            list(&self.plan, |t| quote(t)),
            self.facts.json()
        )
    }
}

impl Proposals {
    /// The JSON members `"proposals":[...],"unsolved":[...],"enemy_plan":{...}`
    /// (no braces around them).
    pub fn json_members(&self) -> String {
        let proposals = list(&self.proposals, |p| {
            let others = list(&p.others, |(o, planned)| {
                format!("{{\"objective\":{},{}}}", quote(o.letter()), planned.json())
            });
            format!(
                "{{\"objectives\":{},\"turn\":{},{},\"others\":{others}}}",
                list(&p.objectives, |o| quote(o.letter())),
                quote(&p.turn),
                p.first.json()
            )
        });
        format!(
            "\"proposals\":{proposals},\"unsolved\":{},\"enemy_plan\":{{{}}}",
            list(&self.unsolved, |o| quote(o.letter())),
            self.enemy.json()
        )
    }
}
