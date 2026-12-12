import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1992 AutoplayToggle: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1992" } });
  await measure(app, "1992 AutoplayToggle theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
