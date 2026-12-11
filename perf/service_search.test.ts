import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2414 ServiceSearch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2414" } });
  await measure(app, "2414 ServiceSearch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2414 SERVICESEARCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
