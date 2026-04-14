const wsUrl = `ws://${location.host}/ws`;

let ws;
let reconnectTimer = null;
let lastSeq = -1;

const inputState = {
  move: [0, 0, 0],
  rotate: [0, 0, 0],
};

const wsStatusEl = document.getElementById("ws-status");
const seqEl = document.getElementById("seq");
const valueEls = {
  lat: document.getElementById("lat"),
  lon: document.getElementById("lon"),
  alt: document.getElementById("alt"),
  yaw: document.getElementById("yaw"),
  pitch: document.getElementById("pitch"),
  roll: document.getElementById("roll"),
};

const keyMap = {
  KeyW: ["move", 0, 1],
  KeyS: ["move", 0, -1],
  KeyA: ["move", 1, 1],
  KeyD: ["move", 1, -1],
  KeyQ: ["move", 2, -1],
  KeyE: ["move", 2, 1],
  ArrowLeft: ["rotate", 0, -1],
  ArrowRight: ["rotate", 0, 1],
  ArrowUp: ["rotate", 1, 1],
  ArrowDown: ["rotate", 1, -1],
  PageUp: ["rotate", 2, 1],
  PageDown: ["rotate", 2, -1],
};

const scrollKeys = new Set([
  "ArrowLeft",
  "ArrowRight",
  "ArrowUp",
  "ArrowDown",
  "PageUp",
  "PageDown",
]);

function setWsStatus(status) {
  wsStatusEl.innerHTML = status;
}

function formatNumber(value, digits) {
  const num = Number(value);
  return Number.isFinite(num) ? num.toFixed(digits) : "--";
}

function updateDisplay(snapshot) {
  valueEls.lat.innerHTML = formatNumber(snapshot.gps[0], 6);
  valueEls.lon.innerHTML = formatNumber(snapshot.gps[1], 6);
  valueEls.alt.innerHTML = formatNumber(snapshot.gps[2], 6);
  valueEls.yaw.innerHTML = formatNumber(snapshot.rot[0], 2);
  valueEls.pitch.innerHTML = formatNumber(snapshot.rot[1], 2);
  valueEls.roll.innerHTML = formatNumber(snapshot.rot[2], 2);
  seqEl.innerHTML = String(snapshot.seq);
}

function scheduleReconnect() {
  if (reconnectTimer !== null) {
    return;
  }

  setWsStatus("Reconnecting");
  reconnectTimer = window.setTimeout(() => {
    reconnectTimer = null;
    connectWebSocket();
  }, 2000);
}

function connectWebSocket() {
  if (ws && (ws.readyState === WebSocket.OPEN || ws.readyState === WebSocket.CONNECTING)) {
    return;
  }

  setWsStatus("Connecting");
  ws = new WebSocket(wsUrl);

  ws.addEventListener("open", () => {
    lastSeq = -1;
    setWsStatus("Connected");
  });

  ws.addEventListener("message", (event) => {
    try {
      const snapshot = JSON.parse(event.data);
      if (typeof snapshot.seq !== "number" || snapshot.seq <= lastSeq) {
        return;
      }

      updateDisplay(snapshot);
      lastSeq = snapshot.seq;
    } catch (error) {
      console.error("Failed to handle WebSocket message", error);
    }
  });

  ws.addEventListener("close", () => {
    ws = null;
    setWsStatus("Disconnected");
    scheduleReconnect();
  });

  ws.addEventListener("error", () => {
    setWsStatus("Error");
    scheduleReconnect();

    if (ws && ws.readyState !== WebSocket.CLOSING && ws.readyState !== WebSocket.CLOSED) {
      ws.close();
    }
  });
}

function sendInputState() {
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify(inputState));
  }
}

function handleKeyDown(event) {
  const mapping = keyMap[event.code];
  if (!mapping) {
    return;
  }

  if (scrollKeys.has(event.code)) {
    event.preventDefault();
  }

  const [group, index, value] = mapping;
  inputState[group][index] = value;
  sendInputState();
}

function handleKeyUp(event) {
  const mapping = keyMap[event.code];
  if (!mapping) {
    return;
  }

  if (scrollKeys.has(event.code)) {
    event.preventDefault();
  }

  const [group, index] = mapping;
  inputState[group][index] = 0;
  sendInputState();
}

window.addEventListener("keydown", handleKeyDown);
window.addEventListener("keyup", handleKeyUp);
window.addEventListener("load", () => {
  document.body.focus();
});

document.body.focus();
connectWebSocket();
