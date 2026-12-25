with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
package Ricemath_Measured with SPARK_Mode => Off, Pure is
   --  A nominal value with its standard deviation. Std_Dev 0 means exact.
   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   Max_Inputs : constant := 6;

   --  Correlation of the inputs in the order of the plain function.
   type Correlation is array (Positive range <>, Positive range <>) of Real;

   type Note_Kind is (None, Near_Limit, Unavailable);

   type Gradient is array (1 .. Max_Inputs) of Real;

   --  Raised when the value of an unavailable output is read.
   Unavailable_Output : exception;

   --  The result of an uncertain call: value, std_dev, gradient and a note, or an error.
   type Measured_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Raw_Value : Real := 0.0;
            Std_Dev   : Real := 0.0;
            Grad      : Gradient := [others => 0.0];
            Note      : Note_Kind := None;
            Note_Text : Ricemath_Ht_Hx.Text;

         when False =>
            Failure : Ricemath_Ht_Hx.Error;
      end case;
   end record;

   --  One result for each output of a function with more than one output.
   type Measured_Results is array (Positive range <>) of Measured_Result;

   --  The value. Raises Unavailable_Output when the note is Unavailable.
   function Value (R : Measured_Result) return Real
   with Pre => R.Ok;

   --  The text of the note; empty when there is nothing to report.
   function Image (R : Measured_Result) return String
   with Pre => R.Ok;

   --  Build a result. N is the number of inputs; Note_Text is used when Note is not None.
   function Make
     (Value, Std_Dev : Real;
      Grad           : Gradient;
      Note           : Note_Kind := None;
      Text           : String := "") return Measured_Result;

   function Unavailable (Reason : String) return Measured_Result;

   --  sqrt (sum over i, j of g(i) g(j) u(i) u(j) r(i, j)) with identity r when Corr is null.
   function Combined
     (G : Gradient; U : Gradient; N : Positive; Corr : Correlation)
      return Real;

   function Identity (N : Positive) return Correlation;

   --  Check the std_dev inputs; return an empty text when all are valid, else the name.
   function Bad_Std_Dev (U : Gradient; N : Positive) return Natural;
end Ricemath_Measured;
