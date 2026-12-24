#Python 3.15.3
from random import choice
from time import time

"""
puzzle designer has a vendetta against bruteforcing huh

I guess we gotta bruteforce even harder:

1. Start pressing buttons at random. Record each resulting value.
2. Let that bitch run for idk like 60 seconds.

lmao it works. 22 million random button presses is enough for my input 
"""

buttons = open("input.txt").read().split(" ") #Load [buttons] into list of str.
buttons = [button[1:-1] for button in buttons] #Remove square brackets.

numbers = set() #Set of unique achievable displayed numbers.
v:int = 0 #Displayed value.

for i in range(0,60): #Repeat 60 times.

  endTime = time() + 1 #Calculate time 1 second from now.
  while time() < endTime: #Spam buttons until we reach that time.
    b = choice(buttons) #Pick a random button.

    #Press it.
    if len(b) == 1: newV = int(str(v) + b) #Append single digit to existing value.
    elif b[0] == "*": newV = v * int(b[1]) #Multiply button.
    elif b[0] == "/": newV = v // int(b[1]) #Divide button. Floor the result if decimal.
    elif "->" in b: newV = int(str(v).replace(b[0], b[3])) #Replace all A with B.
    elif b == "oct": newV = int(f"{v:o}") #Octal button.
    elif b == "bksp": newV = 0 if not (val := str(v)[:-1]) else int(val) #Getting fancy.

    if len(str(newV)) > 4: continue #Ignore button press if result exceeds 4 digits.
    v = newV #Update displayed value after button press.
    numbers.add(v) #Add resulting value to set of achievable numbers.

  print(f"In {i+1} seconds found {len(numbers)} unique numbers")

print(f"Sum of reachable numbers: {sum(numbers)}")