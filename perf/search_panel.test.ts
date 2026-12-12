import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1259 SearchPanel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1259" } });
  await measure(app, "1259 SearchPanel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
