# Specifications

This document contains specifications of the RPlox project and it's (general) TODO list.

## Rules and how the game works

- The game's field is a 6x13 grid.
- Falling vertical lines will come in 3 ploxes, these can be previewed before appearing on the field and at the bottom if ghost mode is enabled.
- Lines start falling only once the player is done scorring.
- These lines will contain varrying colors (in plato being red, green, purple, yellow, purple, blue).
- You can move these lines left and right, make them fall at the bottom at once and change the disposition of the ploxes composing it.
- If 3 ploxes of the same color or more are aligned, wether it's horizontally, vertically or diagonally, the player scores and they disappear.
- A player loses if a plox reaches the end of the field. (14th line of the grid)

### Multiplayer (bonus)

- A player wins once the other lost.
- When a player scores, ploxes of the same colors will appear for the other player, like so :
  - 3 ploxes : same color, 1 plox positioned at the middle of the scored line of plox.
  - more than 3 ploxes : 1 added plox per plox (starting from third one).
  - combos : if a player scores twice in one move, then a line of randomly selected colors from what was scored will fall for the opponnent.
  - multiple combos : if the player scores more than twice, then there will be multiple lines falling in a row for the opponnent.
- Ploxes scorred from the opponnent will only fall once the player plays his move, he will also be able to preview them.

## Todo list

- [x] Open a window
- [x] Generate a plox on screen
- [ ] Create game field (6x13 grid)
- [ ] Make the plox fall
- [ ] Generate random ploxes
- [ ] Generate random lines of ploxes
- [ ] implement movement
  - [ ] left
  - [ ] right
  - [ ] fast fall
  - [ ] shift
- [ ] Make 3 ploxes disappear
  - [ ] Horizontally
  - [ ] Vertically
  - [ ] Diagonally
- [ ] Have the lines previewed
  - [ ] About to fall
  - [ ] Falling (ghost mode)
- [ ] Implement score
- [ ] Implement losing

### Multiplayer will be considered later in the project.
