#Python 3.15.3

#wtf this is hard for day 2

program = open("input.txt").read()

w = "roygbv" * 1000 #Repeating waypoint string.
distance = 0

for i in program: #For each instruction.
  #Get index of first occurrence of specified char AFTER current position, and add it to total, plus one.
  distance += w[distance+1:].find(i) + 1

print(f"{distance = }")