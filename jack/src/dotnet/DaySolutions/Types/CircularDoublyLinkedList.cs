using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Text;
using System.Threading.Tasks;

namespace Day01.Types
{
    /// <summary>
    /// Implementation of a rudimentary circular doubly linked list.
    /// </summary>
    /// <typeparam name="T"></typeparam>
    public class CircularDoublyLinkedList<T>
    {
        private Node<T> _head = null;
        private Node<T> _current = null;
        private Node<T> _tail = null;

        /// <summary>
        /// How mny jumps have been made to get to the position in the list so far relative to head.
        /// </summary>
        public int JumpCount { get; private set; } = 0;
        
        /// <summary>
        /// Inserts new node inbetween the current end and current head. 
        /// </summary>
        /// <param name="data">Value to store in the list.</param>
        public void InsertNodeBetweenEndAndStart(T data)
        {
            Node<T> newNode = new Node<T>(data);

            if (_head == null)
            {
                _head = newNode;
                _current = newNode;
            }

            newNode.PreviousNode = _current;
            newNode.NextNode = _head;
            _tail.NextNode = newNode;
            _tail = newNode;

        }

        /// <summary>
        /// Looks at the data in the next node
        /// </summary>
        /// <returns> The data stored in the node ahead.</returns>
        public T PeekAhead()
        {
            return _current.NextNode.Data;
        }

        /// <summary>
        /// Looks at the data in the previous node.
        /// </summary>
        /// <returns> The data stored in the node behind. </returns>
        public T PeerBack()
        {
            return _current.PreviousNode.Data;
        }

        /// <summary>
        /// Traverses the list forwards by one node.
        /// </summary>
        public void GoToNextNode()
        {
            JumpCount++;
            _current = _current.NextNode;
        }

        /// <summary>
        /// Traverses the list backwards by one node.
        /// </summary>
        public void GoToPreviousNode()
        {
            JumpCount++;
            _current = _current.PreviousNode;
        }

        /// <summary>
        /// Gets the data stored in the current node in the list.
        /// </summary>
        /// <returns> data value of the current node</returns>
        public T GetCurrentNodeData()
        {
            return _current.Data;
        }

    }


    internal class Node<T>
    {
        public Node<T> PreviousNode { get; set; } = null;
        public Node<T> NextNode { get; set; } = null;

        public T Data { get; private set;}

        public Node(T data)
        {
            Data = data;
        }


    }
}
