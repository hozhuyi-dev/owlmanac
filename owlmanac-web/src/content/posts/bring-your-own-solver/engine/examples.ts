import bakery from "../examples/bakery.py?raw";
import bracket from "../examples/bracket.py?raw";
import can from "../examples/can.py?raw";
import roof from "../examples/roof.py?raw";
import yours from "../examples/yours.py?raw";

/** What the editor can start from. The first is the one it opens on. */
export const EXAMPLES = [
  { id: "can", name: "Drinks can", source: can },
  { id: "bakery", name: "Bakery", source: bakery },
  { id: "bracket", name: "Steel bracket", source: bracket },
  { id: "roof", name: "Roof", source: roof },
  { id: "yours", name: "Your own", source: yours },
];
