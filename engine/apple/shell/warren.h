// The engine, as Swift sees it (apple/src/lib.rs).
#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
typedef void *Warren;
Warren warren_new(void *layer, float w, float h, float px, const char *house, const char *sample);
char *warren_why(void);
void warren_notes(const char *path);
uint32_t warren_shown(Warren);
void warren_resize(Warren, float w, float h, float px, float top, float bottom);
bool warren_frame(Warren, float dt);
void warren_down(Warren, float x, float y);
void warren_move(Warren, float x, float y);
void warren_up(Warren);
void warren_wheel(Warren, float x, float y, float dx, float dy, uint32_t phase);
void warren_clock(Warren, int64_t ms, int32_t from_greenwich);
void warren_zone(Warren, const char *name);
void warren_front(Warren, bool on);
void warren_second(Warren, float x, float y);
void warren_manner(Warren, const char *lang, bool dark);
void warren_still(Warren, bool); // less that moves, please
bool warren_points(Warren, float x, float y);
void warren_key(Warren, const char *key);
void warren_typed(Warren, const char *text, bool done);
void warren_typing(Warren, bool on);
void warren_keyboard(Warren, float height);
void warren_bell(Warren, uint8_t may);
bool warren_names_open(Warren);
bool warren_mend_last(Warren);
void warren_font(Warren, const char *id, const uint8_t *bytes, size_t n);
void warren_room(Warren, uint64_t bytes);
void warren_ease(Warren);
float warren_quiet(Warren);
void warren_fingers(Warren, bool on);
/// Two fingers: true while something on the page is in both of them.
bool warren_pinch(Warren, float ax, float ay, float bx, float by);
/// Two fingers on a trackpad: what is being laid comes `k` times closer. False: nothing is.
bool warren_closer(Warren, float k);
void warren_cancel(Warren);
bool warren_top_dark(Warren);
void warren_device(Warren, const char *token);
char *warren_spoken(Warren);
bool warren_card(Warren, uint32_t which, uint8_t *out, size_t n);
void warren_missed(Warren, uint32_t id); // it did not come: the engine asks again later
void warren_photo(Warren, uint32_t id, uint32_t w, uint32_t h, const uint8_t *rgba);
void warren_poster(Warren, uint32_t world, uint32_t w, uint32_t h, const uint8_t *rgba);
void warren_film(Warren, uint32_t world, uint32_t w, uint32_t h, const uint8_t *bgra, uint32_t row);
void warren_clip(Warren, uint32_t photo, uint32_t w, uint32_t h, const uint8_t *bgra, uint32_t row);
void warren_clip_hushed(Warren);
void warren_keyed(Warren, const char *seek); // how the keys are called that lead to the search field: "⌘K"
void warren_carries(Warren, bool on); // this app has the page that carries sound (Live.swift)
void warren_live_said(Warren, const char *json);
void warren_show_said(Warren, const char *json);
void warren_add_clip(Warren, const char *key, float shape, float seconds, const char *film, bool cut); // an empty key: one is being made ready
void warren_photos_coming(Warren, uint32_t n); // so many are being made ready, each ends in one of the three below, in that order. 0: none was chosen
float warren_film_long(Warren); // how many seconds of a film are taken for where the next one goes
void warren_add_paper(Warren, const char *key, const char *name, const char *kind, uint64_t size); // a file that is no picture; an empty key: too large to be read
void warren_paper_is(Warren, uint32_t how); // an ask for a file: 0 it did not come, 1 it lies in Downloads, 2 nothing needs to be said
void warren_drags(Warren, bool on); // pictures are held over the window
void warren_caret(Warren, float up, float down); // where the caret stands, from the top of the field
void warren_glass(Warren, bool on); // the system has glass of its own for the five keys
void warren_icons(Warren, bool on); // the app can stand under another picture here
void warren_sign(const char *path, uint32_t px, uint8_t *out); // one of our signs, px by px, how much of each point it covers
void warren_lens(Warren, bool on); // this machine has a camera
void warren_climbs(Warren, uint32_t id, float part); // how much of an upload is there
void warren_add_photo(Warren, const char *key); // "my-<name>", and "#" with how it is shaped (wide by high)
void warren_dropped(Warren, float x, float y);
void warren_add_song(Warren, const char *key, const char *title, const char *by); // the song of their page, "my-<name>.m4a"; or "coming", "bad", "long"
void warren_no_photo(Warren); // what they chose cannot be read: the app says so
void warren_said(Warren, const char *room, const char *text);
char *warren_news(Warren);
char *warren_house(Warren);
void warren_answer(Warren, uint32_t id, uint32_t status, const char *body);
void warren_socket(Warren, bool on);
void warren_ended(Warren);
void warren_heard(Warren, const char *text);
void warren_go(Warren, const char *path);
void warren_song(Warren, float at, float length, bool playing);
void warren_human(Warren, const char *token);
void warren_idle(Warren, float dt);
char *warren_worlds(void);
void warren_drop(char *);
bool warren_pixels(Warren, uint8_t *out, size_t n);
