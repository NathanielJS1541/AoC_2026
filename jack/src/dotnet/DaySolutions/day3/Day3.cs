using AdventOfCode.Attributes;
using AdventOfCode.Interfaces;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Runtime.ExceptionServices;
using System.Text;
using System.Threading.Tasks;

namespace AdventOfCode.Solutions
{
    [DayAttribute(3)]
    public class Day3 : IDay
    {
        /// <summary>
        /// Runs the base solution to day 3.
        /// </summary>
        /// <param name="path"> Path to the input file. </param>
        public void RunBaseSolution(string path)
        {
            List<List<bool>> map = ParseInputFile(path);
            int numberOfValidSquares = FindSquareSquares(map);

            Console.WriteLine($"The basic puzzle solution is {numberOfValidSquares}.");

        }

        /// <summary>
        /// Runs the extended solution to day 3.
        /// </summary>
        /// <param name="path"> Path to the input file. </param>
        public void RunExtendedSolution(string path)
        {
            List<List<bool>> map = ParseInputFile(path);
            int numberOfValidSquares = FindAllSquares(map);

            Console.WriteLine($"The extended puzzle solution is {numberOfValidSquares}.");
        }

        /// <summary>
        /// Finds square squares from a grid of potential vertices.
        /// </summary>
        /// <param name="vertexGrid"> True in the grid corresponds to the vertex being a valid node </param>
        /// <returns> the number of square squares that can be constructed from the valid vertices in the grid</returns>
        private int FindSquareSquares(List<List<bool>> vertexGrid)
        {
            var numberOfRows = vertexGrid.Count;
            var numberOfColumns = vertexGrid[0].Count;

            int validSquares = 0;

            for(int rowIndex = 0; rowIndex < numberOfRows; rowIndex++)
            {
                for (int columnIndex = 0; columnIndex < numberOfColumns; columnIndex++) 
                {
                    int distanceToRightEdge = numberOfRows - rowIndex;
                    int distanceToBottom = numberOfColumns - columnIndex;

                    int maximumEdgeLength = Math.Min(distanceToBottom, distanceToRightEdge);

                    if (vertexGrid[rowIndex][columnIndex])
                    {
                        
                        for(int edgeLength = 1; edgeLength < maximumEdgeLength; edgeLength++)
                        {
                            bool topRight = vertexGrid[rowIndex][columnIndex + edgeLength];
                            bool bottomLeft = vertexGrid[rowIndex + edgeLength][columnIndex];
                            bool bottomRight = vertexGrid[rowIndex + edgeLength][columnIndex + edgeLength];

                            if (topRight && bottomLeft && bottomRight)
                            {
                                validSquares++;
                            }
                        }

                    }
                }
            }

            return validSquares;
        }
    
        /// <summary>
        /// Checks pairs of coordinates that contain a valid point in the grid to see if when rotated create a square.
        /// Finds both skewed squares and square squares.
        /// </summary>
        /// <param name="squareMap"> A grid of booleans. True in the grid corresponds to a valid point.</param>
        /// <returns> The total number of valid squares, both square and skewed, in the provided grid.</returns>
        private int FindAllSquares(List<List<bool>> squareMap)
        {

            var trueCoordinatesHash = new HashSet<(int, int)>();
            int validSquares = 0;

            // populate the hashset.
            for(int i = 0; i < squareMap.Count; i++)
            {
                for(int j = 0;  j < squareMap[0].Count; j++)
                {
                    if (squareMap[i][j])
                    {
                        var coordinate = (i, j);
                        trueCoordinatesHash.Add(coordinate);
                    }
                }
            }

            foreach((int x1, int y1) in trueCoordinatesHash)
            {
                foreach((int x2,int y2) in trueCoordinatesHash)
                {
                    int dx = x2 - x1;
                    int dy = y2 - y1;

                    // Cannot look at points either behind or above.
                    // This only accepts one edge per potential square. 
                    // So valid squares can only be counted once.
                    if (dx <= 0 || dy < 0)
                        continue;

                    // Rotate the edges clockwise to get the new points in the square.
                    int x3 = x1 + dy;
                    int x4 = x2 + dy;
                    int y3 = y1 - dx;
                    int y4 = y2 - dx;

                    // Check if they are a valid set of edges.
                    if (trueCoordinatesHash.Contains((x3, y3)) && trueCoordinatesHash.Contains((x4, y4)))
                    {
                        validSquares++;
                    }

                }
            }

            return validSquares;

        }

        private char _validVertexToken = '#';

        /// <summary>
        /// Reads the file at the path. Converts this file into a grid of booleans.
        /// </summary>
        /// <param name="path"></param>
        /// <returns>true means the character in the grid position corresponds to the character in the file being the valid vertex character .</returns>
        private List<List<bool>> ParseInputFile(string path)
        {
                   
            List<List<bool>> map = new List<List<bool>>();

            using (StreamReader sr = new StreamReader(path))
            {
                
                string line;

                while ((line = sr.ReadLine()) != null)
                {

                    List<bool> points = new List<bool>();

                    foreach (var character in line)
                    {
                        points.Add(character == _validVertexToken);
                    }

                    map.Add(points);
                   
                }
                
            }

            return map;

        }
    }
}
