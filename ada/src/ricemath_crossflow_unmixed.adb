with Ricemath_Floats;

package body Ricemath_Crossflow_Unmixed
  with SPARK_Mode => Off
is
   --  The series uses binary64 for both caller precisions, as in Rust.
   package Math is new Ricemath_Floats (Real);
   package Wide is new Ricemath_Floats (Long_Float);
   use Types;
   use Ricemath_Ht_Hx;
   type Window_Data is record
      Lo, Hi        : Natural;
      Weight, Total : Long_Float;
   end record;
   function Window (Z : Long_Float) return Window_Data;
   function Window (Z : Long_Float) return Window_Data is
      Eps2     : constant Long_Float := Wide.Epsilon * Wide.Epsilon;
      Mode     : constant Natural := Natural (Long_Float'Truncation (Z));
      M        : Natural := Mode;
      R, Total : Long_Float := 1.0;
      Hi       : Natural;
      Top      : Long_Float;
   begin
      loop
         R := R * Z / Long_Float (M + 1);
         M := M + 1;
         Total := Total + R;
         exit when R <= Eps2;
      end loop;
      Hi := M;
      Top := R;
      M := Mode;
      R := 1.0;
      while M > 0 loop
         R := R * Long_Float (M) / Z;
         M := M - 1;
         Total := Total + R;
         exit when R <= Eps2;
      end loop;
      return (M, Hi, Top, Total);
   end Window;
   function Series (X, Cr : Long_Float) return Long_Float;
   function Series (X, Cr : Long_Float) return Long_Float is
      Y               : constant Long_Float := Cr * X;
      Wx              : constant Window_Data := Window (X);
      Wy              : constant Window_Data := Window (Y);
      Top             : constant Natural := Natural'Max (Wx.Hi, Wy.Hi);
      Floor_N         : constant Natural := Natural'Min (Wx.Lo, Wy.Lo);
      Rx              : Long_Float := Wx.Weight;
      Ry              : Long_Float := Wy.Weight;
      Tx, Ty, S, G, C : Long_Float := 0.0;
      M               : Natural := Top;
   begin
      while M > Floor_N loop
         if M in Wx.Lo .. Wx.Hi then
            Tx := Tx + Rx;
            Rx := Rx * Long_Float (M) / X;
         end if;
         if M in Wy.Lo .. Wy.Hi then
            Ty := Ty + Ry;
            Ry := Ry * Long_Float (M) / Y;
         end if;
         S := S + (Tx / Wx.Total) * (Ty / Wy.Total);
         M := M - 1;
      end loop;
      S := S + Long_Float (Floor_N);
      if S / Y <= 0.5 then
         return S / Y;
      end if;
      Rx := Wx.Weight;
      Ry := Wy.Weight;
      Ty := 0.0;
      M := Top;
      loop
         if M in Wx.Lo .. Wx.Hi then
            C := C + (Rx / Wx.Total) * G;
            Rx := Rx * Long_Float (M) / X;
         end if;
         exit when M <= Wx.Lo;
         if M in Wy.Lo .. Wy.Hi then
            Ty := Ty + Ry;
            Ry := Ry * Long_Float (M) / Y;
         end if;
         G := G + (if M < Wy.Lo then 1.0 else Ty / Wy.Total);
         M := M - 1;
      end loop;
      return 1.0 - C / Y;
   end Series;
   function Inputs (Ntu, Cr : Real; Exact : Boolean) return Result;
   function Inputs (Ntu, Cr : Real; Exact : Boolean) return Result is
   begin
      if not Math.Is_Finite (Ntu) or else Ntu < 0.0 then
         return Failure (Invalid ("ntu", "must be finite and at least 0"));
      elsif Exact and then Ntu > Real (1.0e6) then
         return Failure (Invalid ("ntu", "must be at most 1e6"));
      elsif not Math.Is_Finite (Cr) or else Cr < 0.0 or else Cr > 1.0 then
         return
           Failure
             (Invalid ("cr", "must be finite, at least 0 and at most 1"));
      end if;
      return Success (0.0);
   end Inputs;
   function Value (X : Real) return Result
   is (if Math.Is_Finite (X)
       then Success (X)
       else
         Failure
           (No_Value_Error ("the result is not a finite value of the type")));
   function Crossflow_Unmixed_Effectiveness (Ntu, Cr : Real) return Result is
      Check : constant Result := Inputs (Ntu, Cr, True);
   begin
      return
        (if not Check.Ok
         then Check
         elsif Ntu = 0.0
         then Value (0.0)
         elsif Cr < Math.Epsilon
         then Value (-Math.Exp_M1 (-Ntu))
         else Value (Real (Series (Long_Float (Ntu), Long_Float (Cr)))));
   end Crossflow_Unmixed_Effectiveness;
   function Crossflow_Unmixed_Effectiveness_Approx
     (Ntu, Cr : Real) return Result
   is
      Check           : constant Result := Inputs (Ntu, Cr, False);
      N               : constant Long_Float := Long_Float (Ntu);
      C               : constant Long_Float := Long_Float (Cr);
      P22, P78, Inner : Long_Float;
   begin
      if not Check.Ok then
         return Check;
      elsif Ntu = 0.0 then
         return Value (0.0);
      end if;
      Inner := -N;
      if C /= 0.0 then
         P22 := Wide.Exp (0.22 * Wide.Ln (N));
         P78 := Wide.Exp (0.78 * Wide.Ln (N));
         Inner := P22 * Wide.Exp_M1 (-(C * P78)) / C;
      end if;
      return Value (Real (-Wide.Exp_M1 (Inner)));
   end Crossflow_Unmixed_Effectiveness_Approx;
end Ricemath_Crossflow_Unmixed;
