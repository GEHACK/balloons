-- The first solve of each problem, once certain. Kept, so the flag on a
-- printed ticket never moves to another team.
CREATE TABLE first_solves (
  problem_id TEXT PRIMARY KEY,
  team_id TEXT NOT NULL
);
