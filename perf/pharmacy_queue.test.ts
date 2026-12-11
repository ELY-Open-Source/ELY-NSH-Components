import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0903 PharmacyQueue: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0903" } });
  await measure(app, "0903 PharmacyQueue mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0903 PHARMACYQUEUE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
