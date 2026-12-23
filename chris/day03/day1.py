#Python 3.15.3

#I thought AoC was meant to get slowly harder T_T

map = open("input.txt").read().splitlines() #Read map lines into list without trailing newlines.
map = [list(line) for line in map] #Convert map to list of lists, each containing 1 char.
#This gives a 2D-array-like object indexed using coordinates map[y][x], where (0,0) is the top-left corner.

numSquares = 0

for y, row in enumerate(map): #For each row (store row index and contents).
  for x, val in enumerate(row): #For each point in row (store column index and value).
    if val == ".": continue #Ignore if not a tree.

    #Treat current (x,y) coord as the top-left tree comprising many potential squares.

    for length, val2 in enumerate(row[x+1:], start=1): #For each point to the right of this tree.
      if val2 == ".": continue #Ignore if not a tree.

      #Treat current (x+length, y) coord as the top-right tree in what might be a square.
      #length = side length of potential square.

      try:
        #Check if bottom-left and bottom-right corners of prospective square are trees.
        if map[y + length][x] == "#" and map[y + length][x + length] == "#":
          numSquares += 1
      except: continue #Ignore outside-of-map errors.

print(f"{numSquares = }")