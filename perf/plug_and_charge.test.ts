import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1706 PlugAndCharge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1706" } });
  await measure(app, "1706 PlugAndCharge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1706 PLUGANDCHARGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
