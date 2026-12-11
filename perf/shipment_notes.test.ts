import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0720 ShipmentNotes: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0720" } });
  await measure(app, "0720 ShipmentNotes mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0720 SHIPMENTNOTES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
