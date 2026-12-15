with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Crossflow_Mixed with SPARK_Mode => Off, Pure is
   --  Float arithmetic uses Ada elementary functions. All quantities have no unit.

   --  (1-exp(-cr*(1-exp(-ntu))))/cr; limit 1-exp(-ntu) at cr=0.
   --  Invalid_Input: ntu finite and nonnegative, then cr finite in [0,1].
   --  No_Value: a nonfinite result.
   function Crossflow_Cmax_Mixed_Effectiveness
     (Ntu, Cr : Real) return Types.Result;

   --  1-exp(-(1-exp(-cr*ntu))/cr); limit 1-exp(-ntu) at cr=0.
   --  Invalid_Input: ntu finite and nonnegative, then cr finite in [0,1].
   --  No_Value: a nonfinite result.
   function Crossflow_Cmin_Mixed_Effectiveness
     (Ntu, Cr : Real) return Types.Result;

   --  1/(1/(1-exp(-ntu))+cr/(1-exp(-cr*ntu))-1/ntu); zero at ntu=0.
   --  Invalid_Input: ntu finite and nonnegative, then cr finite in [0,1].
   --  No_Value: a nonfinite result. The small-ntu branch uses a Bernoulli series.
   function Crossflow_Both_Mixed_Effectiveness
     (Ntu, Cr : Real) return Types.Result;

   --  -ln(1-a), a=-ln(1-cr*effectiveness)/cr; a=effectiveness at cr=0.
   --  Invalid_Input: effectiveness then cr must be finite in [0,1].
   --  No_Value: a>=1 or a nonfinite result.
   function Crossflow_Cmax_Mixed_Ntu
     (Effectiveness, Cr : Real) return Types.Result;

   --  -ln(1-b)/cr, b=-cr*ln(1-effectiveness); -ln(1-effectiveness) at cr=0.
   --  Invalid_Input: effectiveness then cr must be finite in [0,1].
   --  No_Value: an unattainable effectiveness or a nonfinite result.
   function Crossflow_Cmin_Mixed_Ntu
     (Effectiveness, Cr : Real) return Types.Result;

   type Peak_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Ntu, Effectiveness : Real := 0.0;

         when False =>
            Failure : Ricemath_Ht_Hx.Error;
      end case;
   end record;

   --  Solve d(effectiveness)/d(ntu)=0; return [ntu, effectiveness], without units.
   --  Invalid_Input: cr must be finite in [0,1]. No_Value: cr=0 or no finite peak.
   --  No_Convergence: the bracketing solver reaches its step limit.
   function Crossflow_Both_Mixed_Peak (Cr : Real) return Peak_Result;

   --  Solve the both-mixed relation on its rising branch; -ln(1-e) at cr=0.
   --  Inputs and result have no unit. Invalid_Input: effectiveness then cr in [0,1].
   --  No_Value: at/above the peak or a nonfinite result. No_Convergence: step limit.
   function Crossflow_Both_Mixed_Ntu
     (Effectiveness, Cr : Real) return Types.Result;
end Ricemath_Crossflow_Mixed;
