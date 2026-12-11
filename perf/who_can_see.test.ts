import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1939 WhoCanSee: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1939" } });
  await measure(app, "1939 WhoCanSee mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1939 WHOCANSEE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
