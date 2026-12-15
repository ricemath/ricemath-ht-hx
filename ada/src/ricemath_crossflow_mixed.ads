with Ricemath_Ht_Hx;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
package Ricemath_Crossflow_Mixed with SPARK_Mode => Off, Pure is
   subtype Result is Types.Result;
   --  Shared checks: argument order is A then Cr; Inv selects [0,1] for A.
   --  Forward A is nonnegative NTU; Cap_Ntu limits it to 1e6 before Cr is checked.
   function Inputs
     (A, Cr : Real; Inv : Boolean := False; Cap_Ntu : Boolean := False)
      return Result;
   --  Return a finite dimensionless value, or No_Value for a nonfinite result.
   function Value (V : Real) return Result;
   --  No_Value for a target at or above the arrangement limit.
   function Above_Largest return Result;
   --  Dimensionless Illinois/bisection root; errors propagate from Evaluate.
   --  No_Value: no bracket. No_Convergence: 200 refinement steps exhausted.
   generic
      with function Evaluate (X : Real) return Result;
   function Solve (Lo, Hi : Real; Grow : Boolean; Target : Real) return Result;
   --  Float arithmetic uses Ada elementary functions; all quantities have no unit.
   --  No_Value: nonfinite results or unattainable effectiveness. No_Convergence: step limit.
   --  Inverse checks: Invalid_Input for effectiveness then cr, each finite in [0,1].
   --  Forward Invalid_Input: ntu finite and nonnegative, then cr finite in [0,1].
   --  (1-exp(-cr*(1-exp(-ntu))))/cr; limit 1-exp(-ntu) at cr=0.
   function Crossflow_Cmax_Mixed_Effectiveness (Ntu, Cr : Real) return Result;
   --  1-exp(-(1-exp(-cr*ntu))/cr); limit 1-exp(-ntu) at cr=0.
   function Crossflow_Cmin_Mixed_Effectiveness (Ntu, Cr : Real) return Result;
   --  1/(1/(1-exp(-ntu))+cr/(1-exp(-cr*ntu))-1/ntu); zero at ntu=0.
   function Crossflow_Both_Mixed_Effectiveness (Ntu, Cr : Real) return Result;
   --  -ln(1-a), a=-ln(1-cr*effectiveness)/cr; a=effectiveness at cr=0.
   function Crossflow_Cmax_Mixed_Ntu (Effectiveness, Cr : Real) return Result;
   --  -ln(1-b)/cr, b=-cr*ln(1-effectiveness); -ln(1-effectiveness) at cr=0.
   function Crossflow_Cmin_Mixed_Ntu (Effectiveness, Cr : Real) return Result;
   type Peak_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Ntu, Effectiveness : Real := 0.0;

         when False =>
            Failure : Ricemath_Ht_Hx.Error;
      end case;
   end record;
   --  Peak: solve d(effectiveness)/d(ntu)=0; return [ntu, effectiveness].
   --  Invalid_Input: cr finite in [0,1]. No_Value: cr=0. No_Convergence: step limit.
   function Crossflow_Both_Mixed_Peak (Cr : Real) return Peak_Result;
   --  Solve the both-mixed relation on its rising branch; -ln(1-e) at cr=0.
   function Crossflow_Both_Mixed_Ntu (Effectiveness, Cr : Real) return Result;
end Ricemath_Crossflow_Mixed;
