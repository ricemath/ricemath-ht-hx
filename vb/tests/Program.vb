Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports RiceMath.HtHx

' Visual Basic checks of the C# assembly: one call of each form, replayed against the data file.
Module Program
    Private failures As Integer
    Private Const CounterflowEffectivenessNumber As Integer = 28
    Private Const RateNumber As Integer = 34
    Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture

    Function Main(args As String()) As Integer
        Run("numbers only", AddressOf NumbersOnly)
        Run("single", AddressOf SingleForm)
        Run("structure", AddressOf StructureForm)
        Run("measured", AddressOf MeasuredForm)
        Run("rejected input", AddressOf Rejected)
        Run("page names", AddressOf PageNames)
        Console.WriteLine(If(failures = 0, "all Visual Basic tests passed", failures.ToString(Inv) & " Visual Basic test group(s) failed"))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok " & name)
        Catch ex As Exception
            failures += 1
            Console.WriteLine("FAIL " & name & ": " & ex.Message)
        End Try
    End Sub

    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Env(name As String, fallback As String) As String
        Dim value As String = Environment.GetEnvironmentVariable(name)
        Return If(String.IsNullOrEmpty(value), fallback, value)
    End Function

    Private Function Bits(x As Double) As Long
        Return BitConverter.DoubleToInt64Bits(x)
    End Function

    Private Function FromHex(cell As String) As Double
        Return BitConverter.Int64BitsToDouble(CLng(ULong.Parse(cell, NumberStyles.HexNumber, Inv)))
    End Function

    ' The rows of the replay data for one function number and one precision.
    Private Function Rows(number As Integer, precision As String) As List(Of String())
        Dim found As New List(Of String())
        For Each line As String In File.ReadAllLines(Env("RICEMATH_HT_HX_RESULTS", "target/vb/fixture_results.tsv"))
            If line.StartsWith("END ", StringComparison.Ordinal) Then Continue For
            Dim row As String() = line.Split(ChrW(9))
            If row(1) = precision AndAlso Integer.Parse(row(2), Inv) = number Then found.Add(row)
        Next
        Check(found.Count > 0, "no replay row for function " & number.ToString(Inv) & " " & precision)
        Return found
    End Function

    Private Function Args(row As String()) As Double()
        Dim list As New List(Of Double)
        For Each cell As String In row(4).Split(","c)
            list.Add(FromHex(cell))
        Next
        Return list.ToArray()
    End Function

    ' Given the replay rows of counterflow_effectiveness, when Visual Basic calls it with doubles, then the bits agree or the error agrees.
    Private Sub NumbersOnly()
        For Each row As String() In Rows(CounterflowEffectivenessNumber, "f64")
            Dim a As Double() = Args(row)
            Try
                Dim got As Double = Hthx.CounterflowEffectiveness(a(0), a(1))
                Check(row(6) = "0" AndAlso Bits(got) = CLng(ULong.Parse(row(5), NumberStyles.HexNumber, Inv)), "row " & row(3))
            Catch ex As HtHxException
                Check(row(6) <> "0" AndAlso row(7) = ex.Field, "error row " & row(3))
            End Try
        Next
    End Sub

    ' Given the 32-bit rows, when Visual Basic calls the Single form, then the bits agree.
    Private Sub SingleForm()
        For Each row As String() In Rows(CounterflowEffectivenessNumber, "f32")
            Dim a As Double() = Args(row)
            Try
                Dim got As Single = Hthx.CounterflowEffectiveness(CSng(a(0)), CSng(a(1)))
                Check(row(6) = "0" AndAlso Bits(got) = CLng(ULong.Parse(row(5), NumberStyles.HexNumber, Inv)), "row " & row(3))
            Catch ex As HtHxException
                Check(row(6) <> "0" AndAlso row(7) = ex.Field, "error row " & row(3))
            End Try
        Next
    End Sub

    ' Given the rows of rate, when Visual Basic calls it, then the three fields of the structure agree.
    Private Sub StructureForm()
        Dim count As Integer = 0
        For Each row As String() In Rows(RateNumber, "f64")
            If row(6) <> "0" Then Continue For
            Dim a As Double() = Args(row)
            Dim got As Rating = Hthx.Rate(CType(CInt(a(0)), Arrangement), CUInt(a(1)), a(2), a(3), a(4), a(5), a(6))
            Dim want As String() = row(5).Split(","c)
            Check(Bits(got.Duty) = CLng(ULong.Parse(want(0), NumberStyles.HexNumber, Inv)), "duty row " & row(3))
            Check(Bits(got.THotOut) = CLng(ULong.Parse(want(1), NumberStyles.HexNumber, Inv)), "hot row " & row(3))
            Check(Bits(got.TColdOut) = CLng(ULong.Parse(want(2), NumberStyles.HexNumber, Inv)), "cold row " & row(3))
            count += 1
        Next
        Check(count > 0, "no good rate row")
    End Sub

    ' Given a measured number, then the value has the bits of the plain call and the standard deviation agrees with a central difference.
    Private Sub MeasuredForm()
        Dim ntu As Double = 2.0
        Dim cr As Double = 0.5
        Dim sd As Double = 0.01
        Dim result As UncertainResult = Hthx.CounterflowEffectiveness(New Measured(ntu, sd), Measured.Exact(cr))
        Check(Bits(result.Value) = Bits(Hthx.CounterflowEffectiveness(ntu, cr)), "value bits")
        Dim delta As Double = 0.000001
        Dim slope As Double = (Hthx.CounterflowEffectiveness(ntu + delta, cr) - Hthx.CounterflowEffectiveness(ntu - delta, cr)) / (2.0 * delta)
        Dim want As Double = Math.Abs(slope) * sd
        Check(Math.Abs(result.StdDev - want) <= 0.000001 * want, "std dev " & result.StdDev.ToString("R", Inv))
        Check(result.Warnings.Count = 0, "unexpected warning")
        Dim closeCall As UncertainResult = Hthx.CounterflowEffectiveness(New Measured(0.01, 0.01), Measured.Exact(0.5))
        Check(closeCall.Warnings.Count = 1, "no near_limit warning")
    End Sub

    ' Given a rejected input, when Visual Basic calls the function, then the exception has the kind and the field.
    Private Sub Rejected()
        Try
            Hthx.CounterflowEffectiveness(-1.0, 1.0)
        Catch ex As HtHxException
            Check(ex.Kind = ErrorKind.InvalidInput, "kind " & ex.Kind.ToString())
            Check(ex.Field = "ntu" AndAlso ex.InputPosition = 0, "field " & ex.Field)
            Return
        End Try
        Throw New InvalidOperationException("no exception")
    End Sub

    ' Given the function names on the page, then each one is a method of the assembly.
    Private Sub PageNames()
        Dim page As String = File.ReadAllText(Env("RICEMATH_HT_HX_PAGE", "vb/README.md"))
        Dim methods As New HashSet(Of String)
        For Each m As MethodInfo In GetType(Hthx).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            methods.Add(m.Name)
        Next
        Dim count As Integer = 0
        For Each line As String In page.Split(ChrW(10))
            If line.StartsWith("### `", StringComparison.Ordinal) Then
                Dim name As String = line.Substring(5).TrimEnd("`"c)
                Check(methods.Contains(name), "the page names " & name & " but the assembly has no such method")
                count += 1
            End If
        Next
        Check(count >= 40, "the page names only " & count.ToString(Inv) & " functions")
    End Sub
End Module
