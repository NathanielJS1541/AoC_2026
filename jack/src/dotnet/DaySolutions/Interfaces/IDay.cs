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
