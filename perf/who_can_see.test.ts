import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1939 WhoCanSee: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1939" } });
  await measure(app, "1939 WhoCanSee theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
