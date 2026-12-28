# Schulte Table Challenge
### by Chris Horton 

A small Rust program that generates Schulte tables — grids of scattered numbers
that you read in ascending order, one after another.

The grid size is up to you: from an easy **2x2** up to a much harder **8x8**.

## How it works

1. Pick a grid size, from 2x2 to 8x8.
2. The program fills the grid with consecutive numbers, shuffled at random.
3. Find and select the numbers in order: 1, then 2, then 3, and so on, until
   the last number in the grid.

For example, a 5x5 table contains the numbers 1 to 25. An 8x8 table contains
the numbers 1 to 64.

## Notes

- **There is no time limit.** Take as long as you like; the program does not
  stop you and does not score you.
- **Results are not compared.** There is no ranking, no personal best and no
  history. Each grid is independent of the others.
- Every grid is shuffled differently, so the layout changes each time you play.

## Grid sizes

| Grid | Numbers | Difficulty |
|------|---------|------------|
| 2x2  | 1 – 4   | Warm-up    |
| 3x3  | 1 – 9   | Easy       |
| 4x4  | 1 – 16  | Medium     |
| 5x5  | 1 – 25  | Classic    |
| 6x6  | 1 – 36  | Hard       |
| 7x7  | 1 – 49  | Very hard  |
| 8x8  | 1 – 64  | Extreme    |

## Build and run

```bash
cargo run