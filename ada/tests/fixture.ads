with Ada.Containers.Vectors;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package Fixture is
   --  The reader of the tab-separated files of tests/fixtures. It follows
   --  the Rust loader and the Go reader: a line that starts with '#' is a
   --  comment, the first other line holds the column names, and a row with
   --  another field count is an error. Errors are values.

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);

   package Row_Vectors is new
     Ada.Containers.Vectors (Positive, Field_Vectors.Vector,
                             Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
      Failed  : Boolean := False;
      Message : Unbounded_String;
      --  When Failed, the text names the source and the line.
   end record;

   function Parse_Text (Name, Text : String) return Table;
   --  Reads a whole file text. Name is used in messages.

   function Read (Path : String) return Table;
   --  Reads the file at Path.

   function Col (T : Table; Name : String) return Natural;
   --  The index of a column, or 0 when it is absent.

   function Split (Text : String; Sep : Character)
      return Field_Vectors.Vector;
   --  The parts of Text between separators. An empty text gives one part.

   procedure Parse_Float
     (Field : String; Value : out Long_Float; Present : out Boolean;
      Ok : out Boolean);
   --  "-" gives Present False. "nan", "inf" and "-inf" parse. A field that
   --  is not a number gives Ok False.
end Fixture;
