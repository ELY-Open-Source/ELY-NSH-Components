import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1325 ArpPattern: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1325" } });
  await measure(app, "1325 ArpPattern mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1325 ARPPATTERN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
