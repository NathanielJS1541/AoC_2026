using AdventOfCode.CommandLine;
using AdventOfCode.Interfaces;
using AdventOfCode.Registry;

namespace AdventOfCode
{
    public class Program
    {
        /// <summary>
        /// Coordinator for running the solutions. 
        /// the
        /// </summary>
        /// <param name="args"> args[0] should be the file path. args[1] should be the day (this must contain the word day followed by a number. White space is ignored"</param>
        static void Main(string[] args)
        {

            string inputFilePath = Parsing.ParsePath(args[0]);
            int day = Parsing.ParseDay(args[1]);

            IDay daySolution = SolutionRegistry.GetSolution(day);

            daySolution.RunBaseSolution(inputFilePath);
            daySolution.RunExtendedSolution(inputFilePath);
        }
    }
}
