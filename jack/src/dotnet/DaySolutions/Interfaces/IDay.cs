using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Threading.Tasks;

namespace AdventOfCode.Interfaces
{
    /// <summary>
    /// Provides the generic requirements for a day solution. 
    /// </summary>
    public interface IDay
    {
        void RunBaseSolution(string path);
        void RunExtendedSolution(string path);
    }
}
