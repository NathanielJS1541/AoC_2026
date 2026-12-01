using System;
using System.Linq;
using System.Reflection;
using AdventOfCode.Interfaces;
using AdventOfCode.Attributes;

namespace AdventOfCode.Registry
{
    public static class SolutionRegistry
    {
        /// <summary>
        /// Uses reflection to get the solution which implements both the IDay interface and has a custom attribute day attribute of the passed day.
        /// </summary>
        /// <param name="day"> required solution day.</param>
        /// <returns> IDay object corresponding to the requested solution if one is present.</returns>
        /// <exception cref="NotImplementedException"> Throws if a solution is not present (the attribute doesn't exist)</exception>
        public static IDay GetSolution(int day)
        {
            var dayType = typeof(IDay).Assembly.GetTypes()
                                               .FirstOrDefault(type =>
                                               
                                                   typeof(IDay).IsAssignableFrom(type)
                                                   && !type.IsAbstract
                                                   && !type.IsInterface
                                                   && type.GetCustomAttribute<DayAttribute>()?.Day == day
                                               );
            if ( dayType == null )
            {
                Console.WriteLine($"Day attribute for {day} cannot be found. Solution is either not implemented or missing attribute.");
                throw new NotImplementedException($"Solution for day {day} is either not implemented or missing its attribute tag");
            }

            return (IDay)Activator.CreateInstance(dayType);

        }
    }
}
