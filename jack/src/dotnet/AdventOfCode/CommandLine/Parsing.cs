using System;
using System.IO;
using System.Security;
using System.Text.RegularExpressions;

namespace AdventOfCode.CommandLine
{
    public static class Parsing
    {

        /// <summary>
        /// Checks the provided day input argument to see if it follows the correct format.
        /// </summary>
        /// <param name="day"> day input argument.</param>
        /// <returns> the parsed and validated day number.</returns>
        /// <exception cref="ArgumentException"></exception>
        public static int ParseDay(string day)
        {
            //This regex ensures the string contains the word day and a token and ignores whitespace.
            //
            Match dayArgumentMatch = Regex.Match(day.ToLower(), @"^\s*d\s*a\s*y\s*(\S+)\s*$");

            if (!dayArgumentMatch.Success)
                throw new ArgumentException("An invalid day input argument was provided.", nameof(day));
            

            if (!int.TryParse(dayArgumentMatch.Groups[1].Value, out int dayNumber))
                throw new ArgumentException("The provided day argument could not be parsed into a day number.", nameof(day));
           

            if (dayNumber <= 0 || dayNumber >= 12)
                throw new ArgumentOutOfRangeException(nameof(dayNumber), dayNumber, "Day number must be between 1 and 12 inclusive.");     

            return dayNumber;

        }

        /// <summary>
        /// Checks that the provided path is valid and points to a real file. 
        /// </summary>
        /// <param name="path"> path to the file</param>
        /// <returns> a fully qualified and validated path to the file. </returns>
        /// <exception cref="FileNotFoundException">Thrown when the file the path is pointing to doesn't exist.</exception>
        public static string ParsePath(string path)
        {
            try
            {
                //If this returns it is a valid path
                string fullPath = Path.GetFullPath(path);

                if (!File.Exists(fullPath))
                    throw new FileNotFoundException("The file at the provided path does not exist.", Path.GetFileName(path));

                if (Path.GetExtension(fullPath).ToLower() != ".txt")
                    throw new ArgumentException("The provided path points to a file of invalid type.", nameof(path));
                

                return fullPath;
            }
            catch (ArgumentNullException)
            {
                throw new ArgumentNullException(nameof(path), "The provided path was null.");
            }
            catch (ArgumentException)
            {                
                throw new ArgumentException("Path is of zero length, contains only white-space, contains invalid characters, or the system could not retrieve the absolute path.", nameof(path));
            }
            catch (SecurityException)
            {                
                throw new SecurityException("Lacking the required permissions to access the path provided.");
            }

            catch (NotSupportedException)
            {                
                throw new NotSupportedException("A colon appears in the path somewhere other than the volume identifier");
            }
            catch (PathTooLongException)
            {
                throw new PathTooLongException("The path provided exceeds the system defined maximum length");
            }
        }
    }
}
