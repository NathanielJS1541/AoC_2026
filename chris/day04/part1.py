#Python 3.15.3
from itertools import product #hehehe more stdlib shortcuts.

"""
omg it's hideous. it's awful. christmas is ruined.

i wasn't bigbrain enough to find a sensible solution to this so
i'm bruteforcing it harder than the raid on osama, as follows:

1. For each damaged barcode, generate every possible repaired barcode using the colours already present.
     e.g. The barcode "??rb" can be repaired to give "rrrb", "rbrb", "brrb" or "bbrb"
   Obviously some of these require shorter instructions than the others, when printed by the stupid printer.

2. For each of these permutations, check if the first two chars are enough to print the whole thing.
   Omit instructions that don't contain at least one each of the colours in the damaged barcode.
     e.g. Can permutation "rbrb" be printed using instruction "br"? What about "rb"?
   
3. If not, check the first three chars of every permutation. Then the first four, and so on, until an
   instruction is found that can be repeated to print the whole thing. This is the shortest instruction
   that is valid for the damaged barcode.

Thank heck each barcode is no more than 8 chars long because the efficiency of this abomination
is something like O(nL^[L+1]) where n is the number of barcodes and L is the average barcode length.

But it runs in like a second. 170k iterations of the innermost 'for' loop, to repair 4000 barcodes.

woop
"""

#Read barcodes into list of str without trailing newlines.
barcodes = open("input.txt").read().splitlines()

totalNumInstructions = 0 #Puzzle answer.

for b in barcodes: #For each possibly-damaged barcode.

  numWildcards = b.count("?") #Count number of ? in barcode.

  unique = list(set(b)) #Find all unique chars (i.e. colours) in string.
  if "?" in unique: unique.remove("?") #Remove "?" from list.

  if len(unique) == 0: #If barcode contains no colours.
    totalNumInstructions += 1 #Then only one instruction needed.
    continue
  if len(unique) == 1: #If barcode contains 1 colour and no ?
    totalNumInstructions += 1 #Then only one instruction needed.
    continue
  if numWildcards == 0: #If barcode contains no missing chars.
    permutations = [b] #Then no bruteforce needed for the wildcards.
  else:
    permutations = [] #List of unique permutations of completed barcode (i.e. wildcards populated).

    #Generate list of all unique combinations of colours in the damaged barcode.
    #Each colour can be used more than once.
    #Limit the length of these combos to the number of wildcards.
    #e.g. The barcode "??rb" will give combos=["rr", "rb", "br", "bb"]
    combos = [''.join(p) for p in product(unique, repeat=numWildcards)]

    for combo in combos: #For each unique combination of missing chars.
      permutation = b #Take the original damaged barcode.
      #Populate its wildcards with this combo/permutation of missing colours.
      for c in combo: permutation = permutation.replace("?", c, 1)
      permutations.append(permutation) #And store it for checking.

  #Now we have a list of all possible repaired barcodes for this given damaged barcode.
  #i.e. this lists every way in which the damaged barcode could be repaired.
  #Now we need to check how many instructions are needed to print each permutation
  #in order to find the shortest instruction that can print this damaged barcode.

  #Sort the permutations by ascending length.
  permutations = sorted(permutations, key=len)
  done = False #Found shortest instruction for this barcode.

  #Test if first two chars of any permutation are enough to print the whole thing.
  #If not then test first three, then first four, and so on.
  for i in range(2, len(b)+1):
    for p in permutations: #For each permutation.

      instruction = p[:i] #Potential valid instruction.

      #Skip instruction if it doesn't contain at least one of each of the colours found in the damaged barcode.
      if len(set(instruction)) < len(unique): continue

      #Check how many times the instr can fit inside the permutation, and how many chars remaining.
      quotient, remainder = divmod(len(p), len(instruction))

      #Print the instruction multiple times until the required length is reached.
      printedBarcode = instruction * quotient + instruction[:remainder]

      #If the barcode printed by this instruction matches the permutation.
      if printedBarcode == p:
        #Then i is the number of instructions needed to print this barcode.
        totalNumInstructions += i
        done = True
        break #Escape innermost for loop ("for p in permutations").

    if done: break #Escape "for i in range" loop and move on to next damaged barcode.

print(f"\n{totalNumInstructions = }")