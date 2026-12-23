with Ada.Containers; use type Ada.Containers.Count_Type;
with Ada.IO_Exceptions;
with Ada.Streams.Stream_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture is

   function Img (N : Natural) return String
   is (Natural'Image (N) (2 .. Natural'Image (N)'Last));

   function Split (Text : String; Sep : Character)
      return Field_Vectors.Vector
   is
      Result : Field_Vectors.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Sep then
            Result.Append (To_Unbounded_String (Text (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Text (Start .. Text'Last)));
      return Result;
   end Split;

   function Parse_Text (Name, Text : String) return Table is
      Result : Table;
      Lines  : constant Field_Vectors.Vector := Split (Text, ASCII.LF);
      Number : Natural := 0;
      Last   : constant Natural := Natural (Lines.Length);
   begin
      for Item of Lines loop
         Number := Number + 1;
         declare
            Line : constant String := To_String (Item);
            Stop : Natural := Line'Last;
         begin
            if Stop >= Line'First and then Line (Stop) = ASCII.CR then
               Stop := Stop - 1;
            end if;
            if Number = Last and then Stop < Line'First then
               null;  --  The empty text after the last line end.
            elsif Stop >= Line'First and then Line (Line'First) = '#' then
               null;
            else
               declare
                  Fields : constant Field_Vectors.Vector :=
                    Split (Line (Line'First .. Stop), ASCII.HT);
               begin
                  if Result.Columns.Is_Empty then
                     Result.Columns := Fields;
                  elsif Fields.Length /= Result.Columns.Length then
                     Result.Failed := True;
                     Result.Message :=
                       To_Unbounded_String
                         ("fixture: " & Name & " line " & Img (Number)
                          & ": " & Img (Natural (Fields.Length))
                          & " fields, expected "
                          & Img (Natural (Result.Columns.Length)));
                     return Result;
                  else
                     Result.Rows.Append (Fields);
                  end if;
               end;
            end if;
         end;
      end loop;
      return Result;
   end Parse_Text;

   function Read (Path : String) return Table is
      use Ada.Streams.Stream_IO;
      File   : File_Type;
      Result : Table;
   begin
      Open (File, In_File, Path);
      declare
         Size : constant Natural := Natural (Ada.Streams.Stream_IO.Size (File));
         Text : String (1 .. Size);
      begin
         String'Read (Stream (File), Text);
         Close (File);
         return Parse_Text (Path, Text);
      end;
   exception
      when Ada.IO_Exceptions.Name_Error | Ada.IO_Exceptions.Use_Error =>
         Result.Failed := True;
         Result.Message :=
           To_Unbounded_String ("fixture: cannot open " & Path);
         return Result;
   end Read;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   procedure Parse_Float
     (Field : String; Value : out Long_Float; Present : out Boolean;
      Ok : out Boolean)
   is
      function From_Bits is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_64, Long_Float);
   begin
      Value := 0.0;
      Present := True;
      Ok := True;
      if Field = "-" then
         Present := False;
      elsif Field = "nan" then
         Value := From_Bits (16#7FF8_0000_0000_0000#);
      elsif Field = "inf" then
         Value := From_Bits (16#7FF0_0000_0000_0000#);
      elsif Field = "-inf" then
         Value := From_Bits (16#FFF0_0000_0000_0000#);
      else
         Value := Long_Float'Value (Field);
      end if;
   exception
      when Constraint_Error =>
         Ok := False;
   end Parse_Float;

end Fixture;
