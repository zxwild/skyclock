// Off-main-thread stereo PCM ring-buffer processor for SkyClock's procedural synthesizer.
// Uses transferable Float32Array chunks over MessagePort so no SharedArrayBuffer or
// COOP/COEP headers are required (fully compatible with GitHub Pages and Android Chrome).

class SkyClockPcmProcessor extends AudioWorkletProcessor {
  constructor() {
    super();
    this.capacity = 24576; // ~512 ms at 48 kHz
    this.lowWater = 4096;  // ~85 ms headroom against main-thread scene spikes
    this.chunkFrames = 2048;

    this.left = new Float32Array(this.capacity);
    this.right = new Float32Array(this.capacity);
    this.readIdx = 0;
    this.writeIdx = 0;
    this.available = 0;
    this.requestInFlight = false;
    this.quantaSinceRequest = 0;
    this.lastL = 0;
    this.lastR = 0;

    this.port.onmessage = (ev) => {
      const data = ev.data;
      if (data instanceof Float32Array) {
        const frames = Math.floor(data.length / 2);
        this.pushInterleaved(data, frames);
        this.requestInFlight = false;
        this.quantaSinceRequest = 0;
      }
    };
  }

  pushInterleaved(interleaved, frames) {
    const cap = this.capacity;
    let w = this.writeIdx;
    let avail = this.available;
    for (let i = 0; i < frames; i++) {
      if (avail >= cap) {
        // Drop oldest sample on extreme overflow to keep latency bounded.
        this.readIdx = (this.readIdx + 1) % cap;
        avail--;
      }
      this.left[w] = interleaved[i * 2];
      this.right[w] = interleaved[i * 2 + 1];
      w = (w + 1) % cap;
      avail++;
    }
    this.writeIdx = w;
    this.available = avail;
  }

  process(_inputs, outputs) {
    const output = outputs[0];
    if (!output || output.length === 0) {
      return true;
    }
    const outL = output[0];
    const outR = output.length > 1 ? output[1] : null;
    const n = outL.length;
    const cap = this.capacity;

    let r = this.readIdx;
    let avail = this.available;
    let lastL = this.lastL;
    let lastR = this.lastR;

    for (let i = 0; i < n; i++) {
      if (avail > 0) {
        lastL = this.left[r];
        lastR = this.right[r];
        r = (r + 1) % cap;
        avail--;
      } else {
        // Gentle exponential decay on underrun prevents harsh DC clicks.
        lastL *= 0.92;
        lastR *= 0.92;
      }
      outL[i] = lastL;
      if (outR) {
        outR[i] = lastR;
      }
    }

    this.readIdx = r;
    this.available = avail;
    this.lastL = lastL;
    this.lastR = lastR;

    if (this.requestInFlight) {
      this.quantaSinceRequest++;
      // Recover automatically if a request was dropped during tab suspend.
      if (this.quantaSinceRequest > 90) {
        this.requestInFlight = false;
        this.quantaSinceRequest = 0;
      }
    }

    if (!this.requestInFlight && this.available < this.lowWater) {
      this.requestInFlight = true;
      this.quantaSinceRequest = 0;
      this.port.postMessage({ need: this.chunkFrames });
    }

    return true;
  }
}

registerProcessor("skyclock-pcm-processor", SkyClockPcmProcessor);
