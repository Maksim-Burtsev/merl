[assembly: System.CLSCompliant(true)]  // f: none
[assembly: System.Diagnostics.CodeAnalysis.SuppressMessage(  // f: none
    "Trimming",  // f: none
    "IL2111")]  // f: none

[System.Flags]  // f: 8-11
enum Access  // f: 8-11
{  // f: 8-11
    Read = 1,  // f: 8-11
    Write = 2,  // f: 8-11
}  // f: 8-11

[System.Serializable]  // f: 15-20
class Reader  // f: 15-20
{  // f: 15-20
    int Read(int[] from)  // f: 17-19
    {  // f: 17-19
        return from[0];  // f: 17-19
    }  // f: 17-19
}  // f: 15-20
