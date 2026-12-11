import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1216 ApiRequestBuilder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1216" } });
  await measure(app, "1216 ApiRequestBuilder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1216 APIREQUESTBUILDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
