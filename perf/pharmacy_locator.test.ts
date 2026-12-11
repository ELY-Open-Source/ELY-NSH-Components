import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0908 PharmacyLocator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0908" } });
  await measure(app, "0908 PharmacyLocator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0908 PHARMACYLOCATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
