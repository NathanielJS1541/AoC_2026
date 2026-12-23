#Python 3.15.3
from collections import Counter

#Load puzzle input into list of str without trailing newlines.
input = open("input.txt").read().splitlines()

bottomThree = Counter(input).most_common()[-3:] #Retrieve 3 least frequently occurring strings.

answer = int(bottomThree[0][0]) * int(bottomThree[1][0]) * int(bottomThree[2][0]) #Multiply them.

print(f"{answer = }")