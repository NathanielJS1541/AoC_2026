#!/usr/bin/env raku

=begin pod

=TITLE Advent of Code 2026

=AUTHOR Dom

Dom's solutions to Advent of Code 2026, in Raku.

This is my first time using Raku. All code was artisinally hand-crafted in
Manchester, by one human and zero robots.

=head2 Usage

First, install L<Raku|https://raku.org/>.

To run challenge day 1 of Advent of Code:

    ./aoc.raku -d1

    ./aoc.raku --day=1 # long form

To run challenge day 1 with the example input from the explanation:

    ./aoc.raku -d1 -e

    ./aoc.raku --day=1 --example # long form

=end pod

use Pod::To::Text;

# Allow -d1 as shorthand for --day=1
my %*SUB-MAIN-OPTS = :numeric-suffix-as-value;

#| Reads the input for a challenge day as a string
sub read-input(
    int $day, #= Which day number to read
    Bool $example #= If true, read example-dayN.txt intsead of dayN.txt
)
{
    my $filename = "input/{$example ?? "example-" !! ""}day$day.txt";
    say "Reading $filename";
    return $filename.IO.slurp;
}

#| Extract all integers from a string "1 2 3" -> (1, 2, 3)
sub to-integers(Str $input) {
    comb(/\d+/, $input).map({ .Int })
};

sub day1($input)
{
    my $numbers = to-integers($input);
    my %counts{Int} of Int;
    %counts{$_}++ for $numbers.list;
    my $sorted = %counts.sort(*.value)>>.key;
    my $answer1 = reduce(&infix:<*>, $sorted.list[*-3..*-1]);
    say "Day 1 part 1 answer is: $answer1";
    my $answer2 = reduce(&infix:<*>, $sorted.list[0..2]);
    say "Day 1 part 2 answer is: $answer2";
}

multi MAIN(
    Bool :$man! #= Print the manual
) {
    say pod2text $=pod;
}

multi MAIN(
    int :d(:$day) = 0, #= Which challenge day to run
    Bool :e(:$example) = False, #= Use the example input
)
{
    die (pod2text $=pod) unless $day > 0;

    say "Running day $day, with {$example ?? "example" !! "real"} input";

    given $day {
        when 1 { day1(read-input($day, $example)) }
        default { say "Day $day isn't done yet" }
    }
}

