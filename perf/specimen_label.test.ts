import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0875 SpecimenLabel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0875" } });
  await measure(app, "0875 SpecimenLabel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0875 SPECIMENLABEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
