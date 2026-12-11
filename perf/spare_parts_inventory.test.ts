import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2210 SparePartsInventory: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2210" } });
  await measure(app, "2210 SparePartsInventory mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2210 SPAREPARTSINVENTORY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
