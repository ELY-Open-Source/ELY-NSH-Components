import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0725 AsnCheckIn: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0725" } });
  await measure(app, "0725 AsnCheckIn mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0725 ASNCHECKIN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
