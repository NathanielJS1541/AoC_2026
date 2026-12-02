using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using AdventOfCode.Attributes;
using AdventOfCode.Interfaces;

namespace AdventOfCode.Solutions
{
    [DayAttribute(1)]
    public class Day1 :IDay
    {
       /// <summary>
        /// Runs the solution for the first level problem for day 1.
        /// </summary>
        /// <param name="path"></param>
        public void RunBaseSolution(string path)
        {
            int[] inputArray = ParseInputFile(path);
            int[] topThreeMostFrequent = TopKFrequentItems(inputArray, 3);

            Console.WriteLine($"The basic puzzle solution is {MultiplyArrayElements(topThreeMostFrequent)}");

        }

        /// <summary>
        /// Runs the solution for the second level problem for day 1.
        /// </summary>
        /// <param name="path"></param>
        public void RunExtendedSolution(string path)
        {
            int[] inputArray = ParseInputFile(path);
            int[] topThreeMostFrequent = BottomKFrequentItems(inputArray, 3);

            Console.WriteLine($"The extended puzzle solution is {MultiplyArrayElements(topThreeMostFrequent)}");
        }

        /// <summary>
        /// Multiplies all array elements by eachother.
        /// </summary>
        /// <param name="array"> array containing integers.</param>
        /// <returns> all numbers in the array multiplied together.</returns>
        private int MultiplyArrayElements(int[] array)
        {
            int runningMultiple = 1;

            foreach (int num in array)
            {
                runningMultiple *= num;
            }

            return runningMultiple;

        }
        private int[] ParseInputFile(string path)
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
        private int[] TopKFrequentItems(int[] inputArray, int k)
        {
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

        /// <summary>
        /// This implements a bucket sort algorithm to determine the k least frequent items in a list of integers.
        /// </summary>
        private int[] BottomKFrequentItems(int[] inputArray, int k)
        {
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
            int[] bottomKValues = new int[k];

            // start at 1 to skip zeroth frequency bin as this is useless
            for (int i = 1; i < frequencyBuckets.Length && topKIndex < k; i++)
            {
                if (frequencyBuckets[i] != null)
                {
                    foreach (var bucket in frequencyBuckets[i])
                    {

                        bottomKValues[topKIndex++] = bucket;

                        if (topKIndex >= k)
                        {
                            break;
                        }

                    }
                }
            }

            return bottomKValues;
        }

    }
}
