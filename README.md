# Advent of Code

As usual, I'm tackling 2026 with rust. Quite honestly programming by hand has decreased a lot in the last year, so this will be a fun flex for my memory and coding muscles.

## 2026 Log

<summary>In progress</summary>
<details>
### Day 1

Easy enough start. Restructured the repo to handle multiple years, and simple hashmap counting + sorting.

### Day 2

The code is ugly, but I think this is nice. It was kind of unclear that the starting position was change-able, but it should just always be 'r'. Looking at this again there's probably an easier way to do this (likely no need to calculate distance on the fly, it could be encoded into the algo)

### Day 3

Sneaky sneaky. My part 1 approach kind of shoe-horned me, and it took a while to generalize it. O(n^2) isn't great but I couldn't think of a better optimization.

### Day 4

This caught me off gaurd for Day 4. Had to iterate and think a lot to arrive at the (pretty simple honestly) solution.

### Day 5

I like how part 1 and part 2 require completely different approaches, this one was fun to think about.

### Day 6

Difficulty spike here ate me alive. Part 1 was easy enough, but part 2 required some chatting with claude to give enough hints to arrive at a solution. Was probably too big brained for me, I don't work enough with coordinate systems.

</details>

## 2025 Log

<summary>I guess I fell off after 5 days, oops</summary>
<details>
### Day 1

I got really tripped up on part two, but I think I eventually got a decent-ish (although confusing) solution.

### Day 2

This one felt a lot easier. Was able to figure out both parts pretty quickly.

I also refactored the repo to have a module per-day, and have the top-level CLI select which day to run and forward args. I might think of a better organization later, we will see.

### Day 3

This one was fun! While the brute force approach is just to compare eveything to everything, it was fun to think about how to optimize this into a single pass.

My solution for part 1 was super hacky, and part 2 forced me to generalize the solution into something cleaner.

### Day 4

Honestly the easiest one so far. There's probably a better way to do this beyond just iterating over a 2D grid (maybe something smarter with adjecnency matrices?) but this was quick and easy enough.

### Day 5

I got a little sick of the organization, so I did some light refactoring to make the code a little more organized, extensible, and readable.

Day 5 was another straightforward day. Part 2 was fun to thing about how to merge ranges vs. just brute forcing everything. I was prety happy with the sort -> merge approach I came up with.
</details>
