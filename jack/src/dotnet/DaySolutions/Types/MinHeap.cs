using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Threading.Tasks;

namespace AdventOfCode.Types
{
    public class MinHeap<TValue, TPriority>
    {
        private List<(TValue Value,TPriority Priority)> _minHeap = new List<(TValue, TPriority)> ();
        private IComparer<TPriority> _comparer = Comparer<TPriority>.Default;

        public int HeapSize => _minHeap.Count;

        /// <summary>
        /// Looks at the lowest priority leaf in the heap. 
        /// </summary>
        /// <returns> The value of the lowest priority leaf.</returns>
        /// <exception cref="InvalidOperationException"> Throws when trying to access an empty heap.</exception>
        public TValue Peek()
        {
            if (_minHeap.Count == 0)
            {

                Console.WriteLine("Peeking at an empty heap is not allowed.");
                throw new InvalidOperationException("Trying to access an empty heap.");

            }
                

            return _minHeap[0].Value;
        }
       
        /// <summary>
        /// Adds a new leaf to the min heap. Bubbles it up into the correct priority position from the end of the array. 
        /// </summary>
        /// <param name="value"></param>
        /// <param name="priority"></param>
        public void Enqueue(TValue value, TPriority priority)
        {

            //Inserts the new leaf at the end of the heap.
            _minHeap.Add((value, priority));

            int childIndex = _minHeap.Count - 1;
            
            // Checks to see if the new leaf is smaller than its parent. 
            // bubbles up to the correct position such that the tree is complete. 
            while(childIndex > 0)
            {
                int parentIndex = (childIndex - 1) / 2; 

                var parentLeaf = _minHeap[parentIndex];
                var childLeaf = _minHeap[childIndex];

                // If the priority of the parent is less than the priority of the child
                // it is in order in the tree.
                if (_comparer.Compare(parentLeaf.Priority, childLeaf.Priority) < 0)
                    break;

                _minHeap[childIndex] = parentLeaf;
                _minHeap[parentIndex] = childLeaf;

                childIndex = parentIndex;

            }
        }

        /// <summary>
        /// Pops the lowest priority leaf off the heap and reheaps the remaining leaves. 
        /// </summary>
        /// <returns> The value of the lowest priority leaf.</returns>
        /// <exception cref="InvalidOperationException"> Throws when trying to access an empty heap.</exception>
        public TValue Dequeue()
        {
            //Heap is empty.
            if (_minHeap.Count == 0) 
            {

                Console.WriteLine("Tried to access an empty min heap.");
                throw new InvalidOperationException("Min heap is already at zero length");

            }

            // This is the leaf with the lowest priority
            var lowestPriorityLeaf = _minHeap[0];

            // Get the last leaf in the heap to be inserted into the beginning to resift into a complete tree.
            var heapLastLeaf = _minHeap[_minHeap.Count - 1];
            _minHeap.RemoveAt(_minHeap.Count - 1);

            // Removing the final element may have removed the only element
            if(_minHeap.Count > 0)
            {


                // Insert the final leaf into the front of the heap so it can be checked against the children and sift through the tree. 
                // This has the benefit of erasing the actual lowest priority from the heap too.
                _minHeap[0] = heapLastLeaf;

                int currentParentIndex = 0;

                while (true)
                {

                    int indexWithLeastPriority = currentParentIndex;
                    int leftChildIndex = (2 * currentParentIndex) + 1;
                    int rightChildIndex = leftChildIndex + 1;

                    //Checks left child against current parent index
                    if(leftChildIndex < _minHeap.Count && _comparer.Compare(_minHeap[indexWithLeastPriority].Priority, _minHeap[leftChildIndex].Priority) >= 0) 
                        indexWithLeastPriority = leftChildIndex;
                    
                    //Checks right child against whichever had the lowest priority out of the current parent and the left child
                    if (rightChildIndex < _minHeap.Count && _comparer.Compare(_minHeap[indexWithLeastPriority].Priority, _minHeap[rightChildIndex].Priority) >= 0)
                        indexWithLeastPriority = rightChildIndex;

                    // The parent was already in the correct place
                    if (indexWithLeastPriority == currentParentIndex)
                        break;

                    // if not swap the least priority leaf with the parent.
                    var currentParentLeaf = _minHeap[currentParentIndex]; 
                    var leastPriorityLeaf = _minHeap[indexWithLeastPriority];

                    _minHeap[currentParentIndex] = leastPriorityLeaf;
                    _minHeap[indexWithLeastPriority] = currentParentLeaf;

                    // The inserted parent has swapped with the least priority leaf.
                    currentParentIndex = indexWithLeastPriority;

                }    
            }

            return lowestPriorityLeaf.Value ;
        }

    }
}
