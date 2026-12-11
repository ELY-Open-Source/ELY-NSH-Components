import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0844 WaitTimeIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0844" } });
  await measure(app, "0844 WaitTimeIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0844 WAITTIMEINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
