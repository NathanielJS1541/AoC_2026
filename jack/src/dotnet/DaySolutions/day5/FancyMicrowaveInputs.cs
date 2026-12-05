using System;
using System.CodeDom;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Threading.Tasks;

namespace AdventOfCode.Solutions.day5
{
    internal class FancyMicrowaveInputs
    {

        /// <summary>
        /// Converts an input string containing a value castable to a 32bit in to its octal representation.
        /// </summary>
        /// <param name="inputValue"></param>
        /// <returns>The input value as if it were an octal number</returns>
        public int ConvertToOctalRepresentation(int inputValue)
        {
            return int.Parse(Convert.ToString(inputValue, 8));
        }

        /// <summary>
        /// Appends a digit onto the end of a input value.
        /// </summary>
        /// <param name="inputValue"> The value to be appended to.</param>
        /// <param name="valueToAppend"> The value to append. </param>
        /// <returns> The input value with the appended digit</returns>
        /// <exception cref="ArgumentOutOfRangeException"> throws if the requested appending value is not a single digit.</exception>
        public int AppendValue(int inputValue, int valueToAppend)
        {
            if (valueToAppend / 10 > 0)
                throw new ArgumentOutOfRangeException(nameof(valueToAppend), valueToAppend, "The value to append must be a single digit from 0-9");


            return (inputValue * 10) + valueToAppend ;

        }

        /// <summary>
        /// Replaces all occurences of a specified digit in an input integer to another specified digit.
        /// </summary>
        /// <param name="inputValue"> The value whose digits will be switched.</param>
        /// <param name="initialDigit"> The digit to switch.</param>
        /// <param name="replacingDigit"> The digit to switch to. </param>
        /// <returns> the value with its digits switched</returns>
        /// <exception cref="ArgumentOutOfRangeException"> Throws if the initial digit or replacing digit aren't single digits. </exception>
        public int SwitchDigit(int inputValue, int initialDigit, int replacingDigit)
        {

            if (initialDigit / 10 > 0)
                throw new ArgumentOutOfRangeException(nameof(initialDigit),initialDigit, "The initial digit value must be 0-9");


            if (replacingDigit / 10 > 0)
                throw new ArgumentOutOfRangeException(nameof(replacingDigit), replacingDigit, "The replacing digit value must be 0-9");

            int result = 0;
            int multiplier = 1;
            int currentDigit = 0;
            
            while(inputValue > 0)
            {
                currentDigit = inputValue % 10;

                if (currentDigit == initialDigit) {

                    currentDigit = replacingDigit;

                }

                result += currentDigit * multiplier;
                multiplier *= 10;
                inputValue /= 10;
            }


            return result;

        }

        /// <summary>
        /// Multiplies a given input by a number in the range of 0-9
        /// </summary>
        /// <param name="inputValue"> input value </param>
        /// <param name="multiplier"> number to multiply by </param>
        /// <returns> input value multiplied by multiplier </returns>
        /// <exception cref="ArgumentOutOfRangeException"> throws if the multiplier is not a single digit </exception>
        public int Multiply(int inputValue, int multiplier)
        {
            if (multiplier / 10 > 0)
                throw new ArgumentOutOfRangeException(nameof(multiplier), multiplier, "The multiplier must be inclusive of the range 0-9.");

            return inputValue * multiplier; 

        }

        /// <summary>
        /// Divides an inputValue by a specified divisor digit.
        /// </summary>
        /// <param name="inputValue"> input value </param>
        /// <param name="divisor"> digit to divide by</param>
        /// <returns> input value divided by the divisor </returns>
        /// /// <exception cref="ArgumentOutOfRangeException"> throws if the divisor is not a single digit </exception>
        public int Divide(int inputValue, int divisor)
        {

            if (divisor / 10 > 0)
                throw new ArgumentOutOfRangeException(nameof(divisor), divisor, "The divisor must be inclusive of the range 0-9");

            return inputValue / divisor;

        }

        /// <summary>
        /// Pops the final digit off the input value.
        /// </summary>
        /// <param name="inputValue"> the value to remove the last digit of</param>
        /// <returns> the input value without its final digit.</returns>
        public int BackSpace(int inputValue)
        {

            return inputValue / 10;

        }

    }
}
