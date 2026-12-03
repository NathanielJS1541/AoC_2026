using AdventOfCode.Interfaces;
using AdventOfCode.Attributes;
using AdventOfCode.Types;
using System.Collections.Generic;
using System.Data;
using System;
using System.IO;
using System.Globalization;

namespace AdventOfCode.Solutions
{
    [DayAttribute(2)]
    public class Day2 : IDay
    {
        /// <summary>
        /// Implements the basic solution for day 2.
        /// </summary>
        /// <param name="path"> path to the input file</param>
        public void RunBaseSolution(string path)
        {
            Queue<char> commandList = ParseInputFileIntoFifo(path);
            int totalDistance = ExecuteCommandList(() => commandList.Count, () => commandList.Peek(), () => commandList.Dequeue());

            Console.WriteLine($"The basic puzzle solution is {totalDistance}");

        }

        /// <summary>
        /// Implements the extended solution for day 2.
        /// </summary>
        /// <param name="path"> path to the input file</param>
        public void RunExtendedSolution(string path)
        {
            MinHeap<char,int> commandList = ParseInputFileIntoMinHeap(path);
            int totalDistance = ExecuteCommandList(() => commandList.HeapSize, () => commandList.Peek(), () => commandList.Dequeue());

            Console.WriteLine($"The extended puzzle solution is {totalDistance}");

        }
        
        /// <summary>
        /// Traverses a command list stored externally by using the delegates in the method paramet
        /// </summary>
        /// <param name="count"> function that gets the number of elements remaining in the command collection</param>
        /// <param name="peek"> function that checks the value of the current command in the command collection</param>
        /// <param name="dequeue"> function to dequeue and executed command </param>
        /// <returns> Gives the number of traversals required to execute the command list. </returns>
        private int ExecuteCommandList(Func<int> count, Func<int> peek, Action dequeue)
        {
            CircularDoublyLinkedList<char> waypointList = GenerateWaypointList();

            while(count() > 0)
            {
                waypointList.GoToNextNode();

                if(waypointList.GetCurrentNodeData() == peek())
                {
                    dequeue();
                }

            }

            return waypointList.JumpCount;

        }

        private static readonly char[] RING = { 'r', 'o', 'y', 'g', 'b', 'v' };
        
        /// <summary>
        /// Generates the circular linked list containing the waypoint set that loops back on itself.
        /// </summary>
        /// <returns> circular waypoint set</returns>
        private CircularDoublyLinkedList<char> GenerateWaypointList()
        {
            var circle = new CircularDoublyLinkedList<char>();

            foreach (char c in RING)
            {
                circle.InsertNodeAtEnd(c);
            }

            return circle;

        }

        /// <summary>
        /// Parses the input file characters into a Fifo buffer.
        /// </summary>
        /// <param name="path"> path to input file</param>
        /// <returns> A queue containing commands in the order they appear in the input file. </returns>
        private Queue<char> ParseInputFileIntoFifo(string path)
        {
            string input = File.ReadAllText(path);

            Queue<char> characterQueue = new Queue<char>();

            foreach(char c in input)
            {
                if (c != '\n')
                {
                    characterQueue.Enqueue(c);
                }
            }

            return characterQueue;

        }

        /// <summary>
        /// Parses input file into a min heap.
        /// </summary>
        /// <param name="path">path to the input file</param>
        /// <returns> a minheap containing the parsed input file.</returns>
        private MinHeap<char,int> ParseInputFileIntoMinHeap(string path)
        {
            string input = File.ReadAllText(path);

            MinHeap<char, int> sortedCharacterQueue = new MinHeap<char,int>();

            foreach (char c in input)
            {
                if (c != '\n')
                {
                    int priority = GetCommandPriority(c);
                    sortedCharacterQueue.Enqueue(c, priority);
                }
            }

            return sortedCharacterQueue;

        }
    
        /// <summary>
        /// Returns the priority of the command list. Lower priority commands are executed first.
        /// To ensure longest distance the commands are sorted in reverse order starting from r.
        /// </summary>
        /// <param name="command"> character corresponding to a command</param>
        /// <returns> The priority of the input command. </returns>
        /// <exception cref="ArgumentException"> Throws when an invalid character is input</exception>
        private int GetCommandPriority(char command)
        {

            int indexInRing = Array.IndexOf(RING, command);

            if (indexInRing < 0)
                throw new ArgumentException("The requested command was not found in the list of commands");

            return (RING.Length - indexInRing) % RING.Length;
            
        }
    }
}
