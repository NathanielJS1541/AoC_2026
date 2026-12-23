#Python 3.15.3
from collections import Counter #Is this cheating? Is stdlib fair game?

#Load puzzle input into list of str without trailing newlines.
input = open("input.txt").read().splitlines()

counts = Counter(input) #Count occurrences of all elements.

topThree = counts.most_common(3) #Retrieve 3 most frequently occurring strings.

answer = int(topThree[0][0]) * int(topThree[1][0]) * int(topThree[2][0]) #Multiply them.

print(f"{answer = }")