Imports System
Imports RiceMath.Gum

Module Program
    Sub Main()
        Dim uc As Double = Gum.CombinedStandardUncertainty({3.0, 4.0}, {1.0, 1.0})
        Console.WriteLine("Combined standard uncertainty: " & uc)
        Try
            Gum.CoverageFactor(1.5, 10)
        Catch e As GumException
            Console.WriteLine(e.Message)
            Console.WriteLine(e.Kind.ToString())
        End Try
    End Sub
End Module
