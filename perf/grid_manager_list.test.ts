import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2439 GridManagerList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2439" } });
  await measure(app, "2439 GridManagerList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
