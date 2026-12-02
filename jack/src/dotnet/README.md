# .NET 4.7.3 implementation
My solutions to this use .net frame work 4.7.3. None of these new fangled frameworks or versions of C#. Due to this dotnet CLI is not supported. 

To build and run :
1. Navigate to jack/src/dotnet/AdventOfCode in the terminal
2. Build and Run:

   ```sh
    msbuild AdventOfCode.csproj /p:Configuration=Release
    .\bin\Release\AdventOfCode.exe "path\to\input.txt" "dayN"
   ```
where N is the day number. (dayN can also have white space just as long it contains consecutive characters d a y and a digit).