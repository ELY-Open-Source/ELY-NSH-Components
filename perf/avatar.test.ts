import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0088 Avatar: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0088" } });
  await measure(app, "0088 Avatar theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
