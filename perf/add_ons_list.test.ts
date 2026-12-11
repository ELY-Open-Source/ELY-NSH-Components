import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1119 AddOnsList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1119" } });
  await measure(app, "1119 AddOnsList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1119 ADDONSLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
