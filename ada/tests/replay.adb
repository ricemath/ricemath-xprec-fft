package body Replay is

   use Ricemath_Xprec_Fft;
   use Fixture;

   function Rows (T : Fixture.Table; Function_Name : String)
      return Rows_Result
   is
      Fc : constant Natural := Col (T, "function");
      Ac : constant Natural := Col (T, "args");
      Ec : constant Natural := Col (T, "error");
      Vc : constant Natural := Col (T, "value");
      Sc : constant Natural := Col (T, "scale");
      Found : Natural := 0;
   begin
      if T.Failed or else Fc = 0 or else Ac = 0 or else Ec = 0
        or else Vc = 0 or else Sc = 0
      then
         return (Count => 0, Failed => True,
                 Message => (if T.Failed then T.Message
                             else To_Unbounded_String ("fixture: no columns")),
                 Items => []);
      end if;
      for F of T.Rows loop
         if To_String (F (Fc)) = Function_Name then
            Found := Found + 1;
         end if;
      end loop;
      if Found = 0 then
         return (Count => 0, Failed => True,
                 Message => To_Unbounded_String
                   ("no fixture rows for " & Function_Name),
                 Items => []);
      end if;
      declare
         Result : Rows_Result (Found);
         Next   : Natural := 0;
      begin
         for F of T.Rows loop
            if To_String (F (Fc)) = Function_Name then
               Next := Next + 1;
               Result.Items (Next) :=
                 (Args  => Split (To_String (F (Ac)), ';'),
                  Error => F (Ec), Value => F (Vc), Scale => F (Sc));
               if To_String (F (Ac)) = ""
                 or else (Length (F (Ec)) > 0 and then Length (F (Vc)) > 0)
                 or else Index (F (Sc), ";") > 0
               then
                  Result.Failed := True;
                  Result.Message :=
                    To_Unbounded_String
                      ("bad fixture row of " & Function_Name);
               end if;
            end if;
         end loop;
         return Result;
      end;
   end Rows;

   function To_Number (Text : String) return Long_Float is
      Value   : Long_Float;
      Present : Boolean;
      Ok      : Boolean;
   begin
      Parse_Float (Text, Value, Present, Ok);
      return (if Ok and then Present then Value else 0.0);
   end To_Number;

   function Gap_Of
     (Got_Hi, Got_Lo, Hi, Lo : Long_Float) return Long_Float
   is (abs ((Got_Hi - Hi) + (Got_Lo - Lo)));

   function Binary_Limit (Hi : Long_Float) return Long_Float
   is (abs Hi * 2.0 ** (-102));

   function Unary_Limit (Scale, Hi : Long_Float) return Long_Float
   is (Scale * abs Hi * 2.0 ** (-100));

   function Unit_Limit (Scale : Long_Float) return Long_Float
   is (Scale * 2.0 ** (-100));

   function Error_Matches
     (E : Ricemath_Xprec_Fft.Error; Spec : String) return Boolean
   is
      Colon : Natural := 0;
   begin
      for I in Spec'Range loop
         if Spec (I) = ':' then
            Colon := I;
            exit;
         end if;
      end loop;
      declare
         Kind : constant String :=
           (if Colon = 0 then Spec else Spec (Spec'First .. Colon - 1));
         Name : constant String :=
           (if Colon = 0 then "" else Spec (Colon + 1 .. Spec'Last));
         Kind_Ok : constant Boolean :=
           (case E.Kind is
              when Invalid_Input => Kind = "invalid_input",
              when Length        => Kind = "length",
              when Overflow      => Kind = "overflow",
              when Write         => Kind = "write");
      begin
         if not Kind_Ok then
            return False;
         elsif Colon = 0 then
            return True;
         end if;
         return (case E.Kind is
                   when Invalid_Input => To_String (E.Input_Name) = Name,
                   when Length        => To_String (E.Length_Name) = Name,
                   when others        => False);
      end;
   end Error_Matches;

   procedure Fail (R : in out Report; Text : String);

   procedure Fail (R : in out Report; Text : String) is
   begin
      R.Failed := R.Failed + 1;
      Append (R.Messages, Text & ASCII.LF);
   end Fail;

   procedure Add_Value_Row
     (R : in out Report; Gap, Limit : Long_Float; Label : String) is
   begin
      R.Rows := R.Rows + 1;
      if Within (Gap, Limit) then
         R.Worst := Long_Float'Max (R.Worst, Gap);
      else
         Fail (R, Label & ": error above limit");
      end if;
   end Add_Value_Row;

   procedure Add_Error_Row
     (R : in out Report; Spec : String;
      Got : Ricemath_Xprec_Fft.Error; Has_Error : Boolean; Label : String) is
   begin
      R.Rows := R.Rows + 1;
      R.Errors := R.Errors + 1;
      if not (Has_Error and then Error_Matches (Got, Spec)) then
         Fail (R, Label & ": error is not " & Spec);
      end if;
   end Add_Error_Row;

end Replay;
