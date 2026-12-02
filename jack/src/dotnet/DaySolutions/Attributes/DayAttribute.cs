using System;

namespace AdventOfCode.Attributes
{
    /// <summary>
    /// Attribute to hold the day of a solution.
    /// </summary>
    [AttributeUsage(AttributeTargets.Class)]
    public sealed class DayAttribute : Attribute
    {

        public DayAttribute(int day)
        {
            Day = day;
        }
        public int Day { get; }

    }
}
