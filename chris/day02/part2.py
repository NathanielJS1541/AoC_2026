#Python 3.15.3
from collections import Counter #Woah throwback to day 1.

program = open("input.txt").read()

counts = Counter(program) #Count frequency of each colour.
distance = 0

for i in "rvbgyo":
  distance += counts[i] * 6 #Increase distance by 6 * num occurrences of instruction.

#Each time we move to next instruction (e.g. run out of r and go to v) we move
#5 steps instead of 6, so subtract 1 for each new instruction type (v/b/g/y/o).
distance -= 5

print(f"{distance = }")