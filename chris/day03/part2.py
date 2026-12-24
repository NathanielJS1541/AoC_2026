#Python 3.15.3

"""
wtf is this puzzle, kill me pls. We counting rhombussies now.

For a tree to be the top-left corner of a rhombus (including squares), there must be a tree
either right of or right-and-below it, which forms the "top-right" corner of the rhombus.

Fuck it we're doing a brute-force search for all rhombi of all possible side lengths,
by first treating each tree in the grid as the top-left corner of many potential rhombi.

Our rhombus side length is now a vector with horizontal and vertical magnitudes,
so we're testing every combination of these magnitudes to search for all rhombi.

Big-O notation of this approach is probably O(n^4) where n = map width. That's only 400 million.

Takes 12 seconds to run: gg ez
"""
#===============================================================================================

map = open("input.txt").read().splitlines() #Read map lines into list without trailing newlines.
map = [list(line) for line in map] #Convert map to list of lists, each containing 1 char.
#This gives a 2D-array-like object indexed using coordinates map[y][x], where (0,0) is the top-left corner.

numRhombi = 0

for y, row in enumerate(map): #For each row (store row index and contents).
  for x, val in enumerate(row): #For each point in row (store column index and value).
    if val == ".": continue #Ignore if not a tree.

    #Treat current (x,y) tree as the top-left corner of many potential rhombi.

    for xLength in range(1, len(map)): #All horizontal magnitudes of side-length vector.
      for yLength in range(0, len(map)): #All vertical magnitudes of side-length vector.
        try:
          #Skip if top-right corner of potential rhombus is not a tree.
          if map[y + yLength][x + xLength] == ".": continue

          #Skip if bottom-left corner of potential rhombus is beyond left edge of map or not a tree.
          if x - yLength < 0 or map[y + xLength][x - yLength] == ".": continue

          #Check if bottom-right corner of potential rhombus is a tree.
          if x + xLength - yLength >= 0 and map[y + yLength + xLength][x + xLength - yLength] == "#":
            numRhombi += 1

        except: continue #Ignore outside-of-map errors on right and bottom sides of map.

print(f"{numRhombi = }")