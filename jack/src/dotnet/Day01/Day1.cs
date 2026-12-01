using System;
using System.Collections.Generic;
using System.Diagnostics.Eventing.Reader;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices.ComTypes;
using System.Text;
using System.Threading.Tasks;

namespace Day01
{
    public static class Day1
    {
        public static void RunBaseSolution(string path)
        {
            int[] inputArray = ParseInputFile(path);
            int[] topThreeMostFrequent = 
        }
        public static void RunExtendedSolution(string path)
        {

        }
        private static int[] ParseInputFile(string path)
        {
            List<int> inputList = new List<int>();

            using (var sr = new StreamReader(path))
            {
                string line;
                int lineNumber = 0;
                while ((line = sr.ReadLine()) != null)
                {
                    lineNumber++;
                    if (!int.TryParse(line, out int value))
                    {
                        throw new FormatException(
                            $"Line {lineNumber} of '{path}' is not a valid integer: '{line}'");
                    }

                    inputList.Add(value);
                }
            }

            return inputList.ToArray();

        }

        /// <summary>
        /// This implements a bucket sort algorithm to determine the k most frequent items in a list of integers.
        /// </summary>
         private static int[] TopKFrequentItems(int[] inputArray, int k)
        {
            if (inputArray.Length == k)
                return inputArray;

            var map = new Dictionary<int, int>();

            foreach (var num in inputArray)
            {

                if (!map.ContainsKey(num))
                {
                    map.Add(num, 0);
                }

                map[num]++;
            }

            var frequencyBuckets = new List<int>[inputArray.Length + 1];

            foreach (var point in map)
            {

                if (frequencyBuckets[point.Value] == null)
                    frequencyBuckets[point.Value] = new List<int>();

                frequencyBuckets[point.Value].Add(point.Key);

            }

            int topKIndex = 0;
            int[] topKValues = new int[k];

            for (int i = frequencyBuckets.Count() - 1; i >= 0 && topKIndex < k; i--)
            {
                if (frequencyBuckets[i] != null)
                {
                    foreach (var bucket in frequencyBuckets[i])
                    {

                        topKValues[topKIndex++] = bucket;

                        if (topKIndex >= k)
                        {
                            break;
                        }

                    }
                }
            }

            return topKValues;
        }

    }
}
