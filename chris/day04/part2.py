#Python 3.15.3
"""
uhhhh the part1 bruteforce approach might be fucked here

Obviously we can't check every possible permutation of completed barcode
because for my input that's 7^13317 = 10^11254 possible permutations.

New plan. Should've done this from the beginning:

1. My input uses all 7 colours, so the shortest instruction must be at least 7 chars long.
   Take the first 7 chars of damaged barcode (even if they contain ?) and repeat them to
   build up a "test" string matching the length of the damaged barcode.
     i.e. simulate what the printer would print using the first 7 chars as its instruction.

2. If the first 7 chars are all ?, skip this instruction length and try 8 chars, and so on.
   This should have a low chance of being a valid instruction, if the damaged barcode is very long.
   Or maybe I got lucky...

3. From the 8th char onwards, compare each char in the damaged barcode against the corresponding
   char in the test string. If they're both colours and don't match, the instruction is invalid, so
   stop comparing and repeat from Step 1 using a longer instruction (i.e. first 8 chars, and so on).

4. If we've compared up until the end of the string and all good, then the instruction is valid.
"""

#Read barcode into str. Remove newlines.
barcode = open("input.txt").read().replace("\n", "")

for l in range(7, len(barcode)): #For each potential valid instruction length, starting from 7.
  if barcode[:l] == "?" * l: continue #If instruction contains only ?, skip it.

  #Check how many times this instruction - when repeated - can fit inside the barcode.
  quotient, remainder = divmod(len(barcode), l)
  #Repeat the instruction multiple times until the required length of "test" barcode is reached.
  test = barcode[:l] * quotient + barcode[:l][:remainder]

  for i in range(8, len(barcode)): #For each index of character pairs in damaged vs test barcodes.
    if barcode[i] != "?" and test[i] != "?" and barcode[i] != test[i]: #If both are colours and don't match.
      break #Instruction is invalid. Break out of inner 'for' loop and try a longer instruction.

  #If completed final iteration of inner 'for' loop, then instruction is valid.
  if i+1 == len(barcode): #Yeah i is still in scope from the above 'for' loop because python is wack.
    print(f"Shortest instruction is {l} chars")
    exit()