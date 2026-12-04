using AdventOfCode.Attributes;
using AdventOfCode.Interfaces;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices.ComTypes;
using System.Text;
using System.Threading.Tasks;

namespace AdventOfCode.day4
{

    [DayAttribute(4)]
    public class Day4 : IDay
    {
        /// <summary>
        /// This runs the basic solution for day 4. This finds the minimum subsequence length for each line in parsedInput 
        /// and sums the total to find the total minimum number of instructions. 
        /// </summary>
        /// <param name="path"> The path to the input file.</param>
        public void RunBaseSolution(string path)
        {
            List<char[]> parsedInput = ParseInputFile(path);
            int totalMinimisedInstructionLength = 0;

            foreach (char[] input in parsedInput)
            {
                int minimumInstructionLength = MinimumLengthPatternSequence(input);
                totalMinimisedInstructionLength += minimumInstructionLength;
            }

            Console.WriteLine($"The basic puzzle solution is {totalMinimisedInstructionLength}");
        }

        /// <summary>
        /// This runs the extended solution for day 4. Identical to basic except it concatenates the parsedInput into a single
        /// sequence of characters rather than multiple character sequences and finds the minimum subsequence length of that.
        /// </summary>
        /// <param name="path"> The path to the input file.</param>
        public void RunExtendedSolution(string path)
        {

            List<char[]> parsedInput = ParseInputFile(path);
            char[] constructedParsedInput = ConstructNewInput(parsedInput);

            int minimumInstructionLength = MinimumLengthPatternSequence(constructedParsedInput);

            Console.WriteLine($"The extended puzzle solution is {minimumInstructionLength}");

        }

        /// <summary>
        /// Implements a sliding window pattern algorithm that finds the minimum length of instruction sequence that when repeated
        /// can regenerate the sequence. Takse ? as a wild card for the sequence, this can be any value in the valid alphabet.
        /// </summary>
        /// <param name="sequence"> The sequence of characters to find the subsequence in.</param>
        /// <returns> Minimum subsequence length that can be used to regenerate the sequence.</returns>
        private int MinimumLengthPatternSequence(char[] sequence)
        {
            // creates a subsequence from 1 to the length of the actual sequence, when the subsequence is valid this loop breaks early
            // coincidentally also the minimum value.
            for (int length = 1; length <= sequence.Length; length++)
            {
                // Create a subsequence of the wildcard value to match to the sequence array
                char[] subSequence = Enumerable.Repeat('?', length).ToArray();
                
                // Assume the subse is valid until it isn't.
                bool validSubSequence = true;
                for (int k = 0; k < sequence.Length; k++)
                {
                    // the sequence value is the wild card. This means that no matter what is in the
                    // subsequence it is a valid character
                    if (sequence[k] == '?')
                        continue;

                    // loops through the subsequence for the length 
                    int r = k % length;

                    if (subSequence[r] == '?')
                    {
                        // populate the subseqeunce value with the current sequence character if a non wild-card character hasn't been seen yet
                        // This works since it is either the first loop of the subsequence or the previously encountered characters in subsequence
                        // were wildcards.
                        subSequence[r] = sequence[k];
                    }
                    else if (subSequence[r] != sequence[k])
                    {
                        // The subsequence is invalid as the subsequence index has been set and it isn't equal to the current
                        // sequence value. Try the next length of sequence. 
                        validSubSequence = false;
                        break;
                    }
                }

                if (validSubSequence) return length;
            }

            return 0;
        }

        /// <summary>
        /// Parses the lines of the input file into a list of character arrays.
        /// </summary>
        /// <param name="path"> Path to the unput file.</param>
        /// <returns> A list of character arrays that contain the individual characters from each line of the input file.</returns>
        private List<char[]> ParseInputFile(string path)
        {

            List<char[]> inputFile = new List<char[]>();

            using (StreamReader sr = new StreamReader(path))
            {

                string line;

                while ((line = sr.ReadLine()) != null)
                {

                    List<char> inputLine = new List<char>();

                    foreach (var character in line)
                    {
                        inputLine.Add(character);
                    }

                    inputFile.Add(inputLine.ToArray());

                }
            }

            return inputFile;

        }
        private char[] ConstructNewInput(List<char[]> parsedInput)
        {
            List<char> appendedListOfCharacters = new List<char>();

            foreach (var line in parsedInput)
            {
                appendedListOfCharacters.AddRange(line);
            }

            return appendedListOfCharacters.ToArray();
        }
    }
}
