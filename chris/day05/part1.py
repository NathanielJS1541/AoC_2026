#Python 3.15.3
from itertools import product #Useful lib huh.

buttons = open("input.txt").read().split(" ") #Load [buttons] into list of str.
buttons = [button[1:-1] for button in buttons] #Remove square brackets.

#Generate every possible 3-button combination of the available buttons.
#Turn this into a list of throuples.
combos = list(product(buttons, repeat=3))

numbers = set() #Set of unique achievable displayed numbers.

for c in combos: #For each 3-button combination.
  v:int = 0 #Value displayed on screen.

  for b in c: #For each button in throuple.
    if len(b) == 1: v = int(str(v) + b) #Append single digit to existing value.
    elif b[0] == "*": v *= int(b[1]) #Multiply button.
    elif b[0] == "/": v //= int(b[1]) #Divide button. Floor the result if decimal.
    elif "->" in b: v = int(str(v).replace(b[0], b[3])) #Replace all A with B.
    elif b == "oct": v = int(f"{v:o}") #Octal button.
    elif b == "bksp": v = 0 if not (val := str(v)[:-1]) else int(val) #Getting fancy.

  numbers.add(v) #Add resulting value to set of achievable numbers.

print(f"Sum of reachable values: {sum(numbers)}")