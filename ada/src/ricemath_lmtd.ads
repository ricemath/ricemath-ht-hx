with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Lmtd with SPARK_Mode => Off, Pure is
   --  Floating arithmetic uses Ada elementary functions.
   subtype Result is Types.Result;
   --  (dt_a-dt_b)/ln(dt_a/dt_b), or dt_a at equality; temperature intervals.
   --  Invalid_Input: dt_a then dt_b finite and positive. No_Value: nonfinite result.
   function Log_Mean_Temperature_Difference (Dt_A, Dt_B : Real) return Result;
   --  Log mean of thi-tco and tho-tci; inputs in one temperature scale, output an interval.
   --  Invalid_Input: first nonfinite temperature in argument order.
   --  No_Value: nonfinite or nonpositive end differences, or nonfinite result.
   function Counterflow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Real) return Result;
   --  Log mean of thi-tci and tho-tco; same units and errors as Counterflow_Lmtd.
   function Parallel_Flow_Lmtd
     (T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Real) return Result;
   type Pr_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            P, R : Real := 0.0;

         when False =>
            Failure : Ricemath_Ht_Hx.Error;
      end case;
   end record;
   --  P=(tout-tin)/(other_in-tin), R=(other_in-other_out)/(tout-tin), dimensionless.
   --  Temperatures use one scale. Invalid_Input: first nonfinite input in argument order.
   --  No_Value: nonfinite differences or ratios, P outside [0,1], or R negative.
   function P_And_R
     (T_In, T_Out, T_Other_In, T_Other_Out : Real) return Pr_Result;
   --  F*counterflow LMTD, with cold-stream P and R; output is a temperature interval.
   --  Invalid_Input: first nonfinite temperature, or unsupported arrangement.
   --  Errors propagate from P_And_R, Correction_Factor and LMTD; No_Value: nonfinite product.
   function Mean_Temperature_Difference
     (A                                          : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Real) return Result;
   --  duty/(F*LMTD), e.g. W/K for W and K. Temperatures use one scale.
   --  Invalid_Input: temperatures in order, then finite nonnegative duty.
   --  Mean_Temperature_Difference errors propagate; No_Value: nonfinite quotient.
   function Ua_From_Temperatures
     (A                                                :
        Ricemath_Ht_Hx.Arrangement;
      T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out, Duty : Real) return Result;
end Ricemath_Lmtd;
