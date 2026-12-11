import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1712 RemoteClimate: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1712" } });
  await measure(app, "1712 RemoteClimate mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1712 REMOTECLIMATE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
