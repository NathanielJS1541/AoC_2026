using Day01;
using System;
using System.Globalization;
using System.IO;
using System.Security;
using System.Text.RegularExpressions;

namespace AdventOfCode
{
    public class Program
    {
        static void Main(string[] args)
        {

            string inputFilePath = ParsePath(args[0]);

            int day = ParseDay(args[1]);

            switch (day)
            {
                case 1:
                    Day1.RunBaseSolution(inputFilePath);
                    Day1.RunExtendedSolution(inputFilePath);
                    break;
                default:
                    throw new NotImplementedException("Solution for this day has not yet been implemented.");
            }

        }

        /// <summary>
        /// Checks the provided day input argument to see if it follows the correct format.
        /// </summary>
        /// <param name="day"> day input argument.</param>
        /// <returns> the parsed and validated day number.</returns>
        /// <exception cref="ArgumentException"></exception>
        private static int ParseDay(string day)
        {
            //This regex ensures the string contains the word day and a token and ignores whitespace.
            //
            Match dayArgumentMatch = Regex.Match(day.ToLower(), @"^\s*day\s*(\S+)\s*$");

            if (!dayArgumentMatch.Success)
            {
                Console.WriteLine("An invalid day input argument was provided.");
                throw new ArgumentException("An invalid day input argument was provided.", nameof(day));
            }

            if (!int.TryParse(dayArgumentMatch.Groups[1].Value, out int dayNumber))
            {
                Console.WriteLine("The provided day argument could not be parsed into the day number.");
                throw new ArgumentException("The provided day argument could not be parsed into a day number.", nameof(day));
            }

            if(dayNumber <=0 || dayNumber >= 12)
            {
                Console.WriteLine("The provided day number is not within the days of Christmas.");
                throw new ArgumentOutOfRangeException(nameof(dayNumber), dayNumber, "Day number must be between 1 and 12 inclusive.");
            }

            return dayNumber;

        }

        /// <summary>
        /// Checks that the provided path is valid and points to a real file. 
        /// </summary>
        /// <param name="path"> path to the file</param>
        /// <returns> a fully qualified and validated path to the file. </returns>
        /// <exception cref="FileNotFoundException">Thrown when the file the path is pointing to doesn't exist.</exception>
        private static string ParsePath(string path)
        {
            try
            {
                //If this returns it is a valid path
                string fullPath = Path.GetFullPath(path);

                if (!File.Exists(fullPath) )
                {
                    Console.WriteLine("Provided file path leads to a non-existent file.");
                    throw new FileNotFoundException("The file at the provided path does not exist.", Path.GetFileName(path));
                }

                if(Path.GetExtension(fullPath).ToLower() != ".txt")
                {
                    Console.WriteLine("The provided path points to an invalid file type.");
                    throw new ArgumentException("The provided path points to a file of invalid type.", nameof(path));
                }

                return fullPath;
            }
            catch (ArgumentNullException)
            {
                Console.WriteLine("The provided path was null.");
                throw;
            }
            catch (ArgumentException)
            {
                Console.WriteLine("Path is of zero length, contains only white-space, contains invalid characters, or the system could not retrieve the absolute path.");
                throw;
            }
            catch (SecurityException)
            {
                Console.WriteLine("Lacking the required permissions to access the path provided.");
                throw;
            }

            catch (NotSupportedException)
            {
                Console.WriteLine("A colon appears in the path somewhere other than the volume identifier");
                throw;
            }
            catch (PathTooLongException)
            {
                Console.WriteLine("The path provided exceeds the system defined maximum length");
                throw;
            }
        }
    }
}
