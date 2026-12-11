import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0719 HazmatDeclaration: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0719" } });
  await measure(app, "0719 HazmatDeclaration mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0719 HAZMATDECLARATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
