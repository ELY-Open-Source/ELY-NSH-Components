import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2257 FmeaTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2257" } });
  await measure(app, "2257 FmeaTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2257 FMEATABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
