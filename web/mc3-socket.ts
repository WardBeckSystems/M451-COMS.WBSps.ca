/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The WebSocket of the MICROCOM matrix engine in the Tap, carried over the Tap's HTTP (HyperText Transfer Protocol) (/api/microcom: open, send,
 * poll, close), and the test that tells if the Tap has the engine.
 *
 * Why a separate file: the transport to the Tap is one job, apart from the screen. mc3.ts uses it.
 */

import type { WebSocketLike } from '../SUB MODULE - Microcom-Simulator/src/mc3/core/engine';
import { tapBase } from '../../src/core/tap-base';

/** The address of the Tap. Why: the matrix engine runs in the Tap. */
const DAEMON = tapBase();
/** The route of the MICROCOM engine in the Tap. Why: each call of the socket goes to it. */
const API = `${DAEMON}/api/microcom`;

/** The ready states of a WebSocket. Why: the software reads readyState as from a WebSocket. */
const CONNECTING = 0, OPEN = 1, CLOSING = 2, CLOSED = 3;

/**
 * The engine's WebSocket over the Tap's HTTP. "open" gives the hello and the snapshot. Each send gives its reply and
 * the messages that waited. A poll each 150 milliseconds takes the broadcasts.
 *
 * Why: the software expects a WebSocket, and the Tap serves HTTP.
 */
export class TapSocket implements WebSocketLike {
  /** The state of the socket, as a WebSocket's. Why: the software reads it. */
  readyState = CONNECTING;
  /** Called when the socket is open. Why: WebSocketLike. */
  onopen: ((event: unknown) => void) | null = null;
  /** Called with each message. Why: WebSocketLike. */
  onmessage: ((event: { data: unknown }) => void) | null = null;
  /** Called when the socket closes. Why: WebSocketLike. */
  onclose: ((event: unknown) => void) | null = null;
  /** Called when the socket fails. Why: WebSocketLike. */
  onerror: ((event: unknown) => void) | null = null;
  /** The id of the connection in the Tap. Why: each call names it. */
  private id = 0;
  /** The timer of the next poll. Why: a close stops it. */
  private timer: ReturnType<typeof setTimeout> | null = null;

  /** Opens the connection in the Tap and starts to poll. Why: a WebSocket opens when it is made. */
  constructor() {
    void this.call('open', {}).then((reply) => {
      if (!reply || typeof reply.id !== 'number') return this.fail();
      this.id = reply.id;
      this.readyState = OPEN;
      this.onopen?.({});
      this.deliver(reply.msgs);
      this.poll();
    });
  }

  /**
   * Sends one call to the Tap (GET with null, else POST). Gives the reply, or null when it fails. Why: each
   * operation of the socket.
   */
  private async call(operation: string, body: Record<string, unknown> | null): Promise<Record<string, any> | null> {
    try {
      const response = body === null
        ? await fetch(`${API}/${operation}?id=${this.id}`, { cache: 'no-store' })
        : await fetch(`${API}/${operation}`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
      return response.ok ? await response.json() : null;
    } catch {
      return null;
    }
  }

  /** Gives each message to onmessage as WebSocket data. Why: the replies carry the waiting messages. */
  private deliver(messages: unknown): void {
    if (!Array.isArray(messages)) return;
    for (const message of messages) if (this.readyState === OPEN) this.onmessage?.({ data: JSON.stringify(message) });
  }

  /** Polls the Tap for broadcasts each 150 milliseconds while open. Why: HTTP has no push. */
  private poll(): void {
    this.timer = setTimeout(async () => {
      if (this.readyState !== OPEN) return;
      const reply = await this.call('poll', null);
      if (!reply) return this.fail();
      this.deliver(reply.msgs);
      this.poll();
    }, 150);
  }

  /** Sends a message to the engine. Why: WebSocketLike. */
  send(data: string): void {
    if (this.readyState !== OPEN) return;
    let message: unknown;
    try { message = JSON.parse(data); } catch { return; }
    void this.call('send', { id: this.id, data: message }).then((reply) => (reply ? this.deliver(reply.msgs) : this.fail()));
  }

  /** Closes the socket and calls onerror and onclose. Why: a failed call ends the connection. */
  private fail(): void {
    if (this.readyState === CLOSED) return;
    this.readyState = CLOSED;
    if (this.timer) clearTimeout(this.timer);
    this.onerror?.({});
    this.onclose?.({});
  }

  /** Closes the connection in the Tap and the socket. Why: WebSocketLike. */
  close(): void {
    if (this.readyState >= CLOSING) return;
    if (this.id) void this.call('close', { id: this.id });
    this.fail();
  }
}

/** Tells if the Tap has the MICROCOM engine (wait at most 1.5 s). Why: else the engine runs in this browser. */
export async function tapHasEngine(): Promise<boolean> {
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), 1500);
  try {
    const response = await fetch(API, { cache: 'no-store', signal: controller.signal });
    return response.ok && !!(await response.json())?.ok;
  } catch {
    return false;
  } finally {
    clearTimeout(timeout);
  }
}
