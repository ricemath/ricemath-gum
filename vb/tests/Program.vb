' Tests of the assembly RiceMath.Gum, called from Visual Basic. A plain program: the exit code is not zero when a test fails.
' One function of each form: numbers only, Single, array, tuple, a result with a standard deviation, a rejected input.
' The data are the replay files that the C# tests read. Run from the repository root or below it.
Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Gum

Module Program
    Private ReadOnly Failures As New List(Of String)()

    Function Main() As Integer
        Run("numbers only", AddressOf NumbersOnly)
        Run("single", AddressOf SingleForm)
        Run("array", AddressOf ArrayForm)
        Run("tuple", AddressOf TupleForm)
        Run("standard deviation", AddressOf StandardDeviation)
        Run("rejected input", AddressOf RejectedInput)
        Run("page", AddressOf PageNames)
        If Failures.Count > 0 Then
            For Each f As String In Failures.Take(40)
                Console.Error.WriteLine("FAIL " & f)
            Next
            Console.Error.WriteLine(Failures.Count & " failure(s)")
            Return 1
        End If
        Console.WriteLine("vb: all tests passed")
        Return 0
    End Function

    Private Sub Run(name As String, test As Action)
        Dim before As Integer = Failures.Count
        Try
            test()
        Catch e As Exception
            Failures.Add(name & ": exception " & e.ToString())
        End Try
        Console.WriteLine("vb: " & name & If(Failures.Count = before, " ok", " FAILED"))
    End Sub

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then
            Failures.Add(message)
        End If
    End Sub

    Private Function RepoFile(relative As String) As String
        Dim dir As String = Directory.GetCurrentDirectory()
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, relative))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then
            Throw New FileNotFoundException(relative)
        End If
        Return Path.Combine(dir, relative)
    End Function

    Private Function Num(s As String) As Double
        Select Case s.ToLowerInvariant()
            Case "nan"
                Return Double.NaN
            Case "inf", "+inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case Else
                Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Numbers(s As String) As Double()
        If s = "-" OrElse s.Length = 0 Then
            Return New Double() {}
        End If
        Return s.Split(","c).Select(AddressOf Num).ToArray()
    End Function

    Private Function Slice(a As Double(), first As Integer, last As Integer) As Double()
        Return a.Skip(first).Take(Math.Max(0, Math.Min(last, a.Length) - first)).ToArray()
    End Function

    Private Function Narrow(a As Double()) As Single()
        Return a.Select(Function(v As Double) CSng(v)).ToArray()
    End Function

    ' One call of the library for a function name of the replay file; Nothing when this program has no call for the name.
    Private Function Call64(name As String, n As Integer, a As Double()) As Double?
        Select Case name
            Case "normal_cdf"
                Return Gum.NormalCdf(a(0))
            Case "normal_quantile"
                Return Gum.NormalQuantile(a(0))
            Case "student_t_cdf"
                Return Gum.StudentTCdf(a(0), a(1))
            Case "combined_standard_uncertainty"
                Return Gum.CombinedStandardUncertainty(Slice(a, 0, n), Slice(a, n, a.Length))
            Case Else
                Return Nothing
        End Select
    End Function

    Private Function Call32(name As String, n As Integer, a As Double()) As Double?
        Select Case name
            Case "normal_cdf"
                Return Gum.NormalCdf(CSng(a(0)))
            Case "normal_quantile"
                Return Gum.NormalQuantile(CSng(a(0)))
            Case "student_t_cdf"
                Return Gum.StudentTCdf(CSng(a(0)), CSng(a(1)))
            Case "combined_standard_uncertainty"
                Return Gum.CombinedStandardUncertainty(Narrow(Slice(a, 0, n)), Narrow(Slice(a, n, a.Length)))
            Case Else
                Return Nothing
        End Select
    End Function

    ' Replays the rows of one fixture file for the named functions; returns the number of rows that were compared.
    Private Function Replay(fixture As String, isSingle As Boolean, names As String()) As Integer
        Dim eps As Double = Math.ScaleB(1.0, If(isSingle, -23, -52))
        Dim col As New Dictionary(Of String, Integer)()
        Dim seen As New HashSet(Of String)()
        Dim rows As Integer = 0
        For Each line As String In File.ReadAllLines(RepoFile(fixture))
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Length = 0 Then
                Continue For
            End If
            Dim f As String() = line.Split(vbTab(0))
            If col.Count = 0 Then
                For i As Integer = 0 To f.Length - 1
                    col(f(i)) = i
                Next
                Continue For
            End If
            Dim name As String = f(col("function"))
            If Not names.Contains(name) Then
                Continue For
            End If
            Dim id As String = fixture & " " & f(0) & " " & f(1) & " args=" & f(col("args"))
            Dim nText As String = f(col("n"))
            Dim n As Integer = If(nText = "-", 0, Integer.Parse(nText, CultureInfo.InvariantCulture))
            Dim want As String = f(col("error"))
            Dim a As Double() = Numbers(f(col("args")))
            Dim y As Double? = Nothing
            Try
                y = If(isSingle, Call32(name, n, a), Call64(name, n, a))
            Catch e As GumException
                If want = "-" Then
                    Failures.Add(id & ": unexpected " & e.Message)
                ElseIf want.StartsWith("InvalidInput:", StringComparison.Ordinal) Then
                    Check(e.Kind = ErrorKind.InvalidInput AndAlso e.Field = want.Substring("InvalidInput:".Length), id & ": expected " & want & ", got " & e.Kind.ToString() & " " & e.Field)
                Else
                    Check(e.Kind.ToString() = want, id & ": expected " & want & ", got " & e.Kind.ToString())
                End If
                rows += 1
                seen.Add(name)
                Continue For
            End Try
            If Not y.HasValue Then
                Continue For
            End If
            rows += 1
            seen.Add(name)
            If want <> "-" Then
                Failures.Add(id & ": expected " & want & ", got " & y.Value.ToString(CultureInfo.InvariantCulture))
                Continue For
            End If
            Dim o As Double = Num(f(col("o")))
            If Double.IsInfinity(o) Then
                Check(y.Value = o, id & ": infinite oracle " & o & ", got " & y.Value)
                Continue For
            End If
            Dim bound As Double = Num(f(col("k"))) * Num(f(col("scale"))) * If(f(col("unit")) = "eps", eps, 1.0)
            Check(Math.Abs(y.Value - o) <= bound, id & ": got " & y.Value & " oracle " & o & " bound " & bound)
        Next
        For Each name As String In names
            Check(seen.Contains(name), fixture & ": no rows of " & name)
        Next
        Return rows
    End Function

    ' Form: numbers only (Double in, Double out), at the tolerance of the C# test.
    Private Sub NumbersOnly()
        Dim rows As Integer = Replay("tests/fixtures/values.tsv", False, New String() {"normal_cdf", "normal_quantile", "student_t_cdf"})
        Check(rows > 50, "too few rows: " & rows)
    End Sub

    ' Form: Single in, Single out.
    Private Sub SingleForm()
        Dim rows As Integer = Replay("tests/fixtures/values_f32.tsv", True, New String() {"normal_cdf", "normal_quantile", "student_t_cdf"})
        Check(rows > 50, "too few rows: " & rows)
    End Sub

    ' Form: arrays in, one number out.
    Private Sub ArrayForm()
        Dim rows As Integer = Replay("tests/fixtures/values.tsv", False, New String() {"combined_standard_uncertainty"})
        Check(rows > 10, "too few rows: " & rows)
        Dim rows32 As Integer = Replay("tests/fixtures/values_f32.tsv", True, New String() {"combined_standard_uncertainty"})
        Check(rows32 > 10, "too few single rows: " & rows32)
    End Sub

    ' Form: a tuple result (acceptance_limits of tests/data/conformity.tsv).
    Private Sub TupleForm()
        Dim count As Integer = 0
        For Each line As String In File.ReadAllLines(RepoFile("tests/data/conformity.tsv"))
            If line.StartsWith("#", StringComparison.Ordinal) Then
                Continue For
            End If
            Dim f As String() = line.Split(vbTab(0))
            If f(0) <> "acceptance_limits" OrElse f(2) <> "-" Then
                Continue For
            End If
            Dim a As Double() = f(1).Split(" "c).Select(AddressOf Num).ToArray()
            Dim limits As (Double, Double) = Gum.AcceptanceLimits(a(0), a(1), a(2), a(3))
            Dim want As String() = f(3).Split(","c)
            Dim tol As Double = Double.Parse(f(6), CultureInfo.InvariantCulture)
            Check(Close(limits.Item1, Num(want(0)), tol) AndAlso Close(limits.Item2, Num(want(1)), tol), "acceptance_limits: " & line)
            count += 1
        Next
        Check(count > 0, "no acceptance_limits rows")
    End Sub

    Private Function Close(got As Double, want As Double, bound As Double) As Boolean
        Return got = want OrElse Math.Abs(got - want) <= bound
    End Function

    ' Form: a result with a standard deviation (McSummary of 1000 values around 3). The tolerance is 0.01, as in the C# test.
    Private Sub StandardDeviation()
        Dim summary As McSummary = Gum.McSummary(Enumerable.Range(0, 1000).Select(Function(i As Integer) 3.0 + 0.001 * (i - 500)).ToArray(), 0.95)
        Check(Math.Abs(summary.Mean - 3.0) < 0.01 AndAlso summary.StandardUncertainty > 0.0, "McSummary: " & summary.ToString())
        Dim relative As Double = Math.Abs(summary.SymmetricHigh - summary.SymmetricLow)
        Check(relative > 0.0, "McSummary interval: " & summary.ToString())
    End Sub

    ' Form: a rejected input. The exception has the kind and the field.
    Private Sub RejectedInput()
        Dim caught As Boolean = False
        Try
            Gum.NormalQuantile(2.0)
        Catch e As GumException
            caught = True
            Check(e.Kind = ErrorKind.InvalidInput AndAlso e.Field.Length > 0 AndAlso e.Reason.Length > 0, "normal_quantile(2): " & e.Message)
        End Try
        Check(caught, "normal_quantile(2) did not throw")
        Try
            Gum.CombinedStandardUncertainty({1.0, 2.0}, {1.0})
            Failures.Add("length mismatch did not throw")
        Catch e As GumException
            Check(e.Kind = ErrorKind.InvalidInput AndAlso e.Field = "u", "length: " & e.Message)
        End Try
    End Sub

    ' Each function name of the page is a member of the assembly.
    Private Sub PageNames()
        Dim text As String = File.ReadAllText(RepoFile("vb/README.md"))
        Dim members As HashSet(Of String) = typeof_Gum().GetMembers(BindingFlags.Public Or BindingFlags.Static).Select(Function(m As MemberInfo) m.Name.Replace("get_", "")).ToHashSet()
        Dim names As List(Of String) = Regex.Matches(text, "^### `(\w+)`", RegexOptions.Multiline).Select(Function(m As Match) m.Groups(1).Value).ToList()
        Check(names.Count >= 50, "the page names " & names.Count & " functions")
        For Each name As String In names
            Check(members.Contains(name), "the page names a function that the assembly lacks: " & name)
        Next
    End Sub

    Private Function typeof_Gum() As Type
        Return GetType(RiceMath.Gum.Gum)
    End Function
End Module
