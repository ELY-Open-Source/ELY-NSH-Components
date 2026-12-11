import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2059 HomepageCurator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2059" } });
  await measure(app, "2059 HomepageCurator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2059 HOMEPAGECURATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
