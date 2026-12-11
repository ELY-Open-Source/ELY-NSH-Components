import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1042 ItemAnalysis: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1042" } });
  await measure(app, "1042 ItemAnalysis mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1042 ITEMANALYSIS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
