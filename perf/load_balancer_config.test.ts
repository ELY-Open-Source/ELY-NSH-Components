import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1245 LoadBalancerConfig: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1245" } });
  await measure(app, "1245 LoadBalancerConfig mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1245 LOADBALANCERCONFIG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
