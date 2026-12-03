/**
 * @file ak_inputbar.c
 * @brief Voice input strip text and geometry (pure). See ak_inputbar.h.
 */

#include "ak_inputbar.h"

#include <string.h>

#include "ak_layout.h"
#include "ak_text.h"
#include "ak_ui.h"

size_t ak_input_escaped_len(const char *s)
{
    size_t n = 0U;
    for (; s != NULL && *s != '\0'; s++) {
        unsigned char c = (unsigned char)*s;
        n += (c == '"' || c == '\\') ? 2U : (c < 0x20U ? 6U : 1U);
    }
    return n;
}

/* Control characters (line breaks, tabs) become spaces, runs of spaces
 * collapse to one; no leading or trailing space. Writes at most cap-1 bytes;
 * `*trunc` tells whether text was left behind for lack of room. */
static size_t input_clean(const char *in, char *out, size_t cap, bool *trunc)
{
    size_t n         = 0U;
    bool   had_space = false;
    *trunc           = false;
    for (; in != NULL && *in != '\0'; in++) {
        unsigned char c = (unsigned char)*in;
        if (c < 0x20U || c == 0x7FU || c == ' ') {
            had_space = n > 0U;
            continue;
        }
        if (n + 1U + (had_space ? 1U : 0U) >= cap) {
            *trunc = true;
            break;
        }
        if (had_space) {
            out[n++]  = ' ';
            had_space = false;
        }
        out[n++] = (char)c;
    }
    out[n] = '\0';
    ak_text_utf8_trim(out);
    return strlen(out);
}

/* An ASCII character that is not a space (a neighbour that needs a separator). */
static bool ascii_word(unsigned char c)
{
    return c != '\0' && c < 0x80U && c != ' ';
}

size_t ak_input_insert(char *buf, size_t *caret, const char *add, bool *clipped)
{
    char   clean[AK_INPUT_TEXT_MAX + 1U];
    size_t have = strlen(buf);
    size_t at   = *caret < have ? *caret : have;
    bool   cut  = false;
    size_t len  = input_clean(add, clean, sizeof(clean), &cut);
    while (at > 0U && at < have && ((unsigned char)buf[at] & 0xC0U) == 0x80U) {
        at--; /* never inside a character */
    }
    bool left  = len > 0U && at > 0U && ascii_word((unsigned char)buf[at - 1U]) && (unsigned char)clean[0] < 0x80U;
    bool right = len > 0U && ascii_word((unsigned char)buf[at]);
    size_t join = left ? 1U : 0U;
    /* Keep room for the space before the old text; given back below when the cut text ends in CJK. */
    size_t hold = right ? 1U : 0U;

    /* Take whole characters while the escaped size fits. */
    size_t used = ak_input_escaped_len(buf) + join + hold;
    size_t take = 0U;
    while (take < len) {
        size_t step = 1U;
        while (take + step < len && ((unsigned char)clean[take + step] & 0xC0U) == 0x80U) {
            step++;
        }
        size_t cost = 0U;
        for (size_t i = 0U; i < step; i++) {
            unsigned char c = (unsigned char)clean[take + i];
            cost += (c == '"' || c == '\\') ? 2U : 1U;
        }
        if (used + cost > AK_INPUT_ESCAPED_MAX || have + join + hold + take + step > AK_INPUT_TEXT_MAX) {
            cut = true;
            break;
        }
        used += cost;
        take += step;
    }
    /* A cut text must not end in a space. */
    while (take > 0U && clean[take - 1U] == ' ') {
        take--;
    }
    if (clipped != NULL) {
        *clipped = cut;
    }
    if (take == 0U) {
        return 0U;
    }
    size_t tail = right && (unsigned char)clean[take - 1U] < 0x80U ? 1U : 0U;

    memmove(buf + at + join + take + tail, buf + at, have - at + 1U);
    if (join != 0U) {
        buf[at] = ' ';
    }
    memcpy(buf + at + join, clean, take);
    if (tail != 0U) {
        buf[at + join + take] = ' ';
    }
    *caret = at + join + take + tail;
    return join + take + tail;
}

size_t ak_input_append(char *buf, const char *add, bool *clipped)
{
    size_t caret = strlen(buf);
    return ak_input_insert(buf, &caret, add, clipped);
}

size_t ak_input_set(char *buf, const char *text, bool *clipped)
{
    buf[0] = '\0';
    return ak_input_append(buf, text, clipped);
}

bool ak_input_pop(char *buf)
{
    return ak_utf8_pop_last(buf);
}

bool ak_input_delete_before(char *buf, size_t *caret)
{
    size_t have = strlen(buf);
    size_t at   = *caret < have ? *caret : have;
    if (at == 0U) {
        return false;
    }
    size_t from = at - 1U;
    while (from > 0U && ((unsigned char)buf[from] & 0xC0U) == 0x80U) {
        from--;
    }
    memmove(buf + from, buf + at, have - at + 1U);
    *caret = from;
    return true;
}

bool ak_input_caret_move(const char *buf, size_t *caret, int dir)
{
    size_t have = strlen(buf);
    size_t at   = *caret < have ? *caret : have;
    if (dir < 0) {
        if (at == 0U) {
            return false;
        }
        do {
            at--;
        } while (at > 0U && ((unsigned char)buf[at] & 0xC0U) == 0x80U);
    } else {
        if (at >= have) {
            return false;
        }
        do {
            at++;
        } while (at < have && ((unsigned char)buf[at] & 0xC0U) == 0x80U);
    }
    *caret = at;
    return true;
}

/* ---- geometry ---- */

uint16_t ak_inputbar_rows(uint16_t lines)
{
    return lines <= 2U ? 2U : 3U;
}

/* The strip is the chat column's width: x from LCD_SIDEBAR_W + 2, a bubble
 * wide (LCD_CHAT_TEXT_W + 2 * LCD_BUBBLE_PAD), 1 px frame and LCD_PAD inside,
 * the right LCD_BAR_W px kept for the scroll bar. */
uint16_t ak_inputbar_text_w(void)
{
    return (uint16_t)(LCD_CHAT_TEXT_W + 2U * LCD_BUBBLE_PAD - 2U - 2U * LCD_PAD - LCD_BAR_W);
}

uint16_t ak_inputbar_lines(const char *text)
{
    return text != NULL && text[0] != '\0' ? ak_text_wrap_count(text, ak_inputbar_text_w()) : 0U;
}

/* Walks the wrapped lines the way ak_inputbar_draw() does. */
void ak_inputbar_caret_pos(const char *text, size_t caret, uint16_t *line, uint16_t *x)
{
    uint16_t    tw  = ak_inputbar_text_w();
    const char *p   = text != NULL ? text : "";
    uint16_t    ln  = 0U;
    uint16_t    cx  = 0U;
    size_t      cur = 0U;
    while (p[cur] != '\0') {
        while (p[cur] == ' ') {
            cur++;
        }
        size_t start = cur;
        size_t len   = ak_text_wrap(p + start, tw);
        if (len == 0U) {
            break;
        }
        size_t end  = start + len;
        size_t next = end;
        while (p[next] == ' ') {
            next++;
        }
        if (caret < next || p[next] == '\0') {
            size_t n = caret > start ? (caret < end ? caret : end) - start : 0U;
            cx       = ak_text_width_n(p + start, n);
            if (cx > tw) {
                cx = tw;
            }
            break;
        }
        ln++;
        cur = next;
    }
    *line = ln;
    *x    = cx;
}

uint16_t ak_inputbar_first_for_caret(const char *text, size_t caret, uint16_t first)
{
    uint16_t line;
    uint16_t x;
    uint16_t rows = ak_inputbar_rows(ak_inputbar_lines(text));
    uint16_t maxf = ak_inputbar_max_first(text);
    ak_inputbar_caret_pos(text, caret, &line, &x);
    if (line < first) {
        first = line;
    } else if (line >= (uint16_t)(first + rows)) {
        first = (uint16_t)(line - rows + 1U);
    }
    return first > maxf ? maxf : first;
}

uint16_t ak_inputbar_max_first(const char *text)
{
    uint16_t lines = ak_inputbar_lines(text);
    uint16_t rows  = ak_inputbar_rows(lines);
    return lines > rows ? (uint16_t)(lines - rows) : 0U;
}

uint16_t ak_inputbar_height(const char *text)
{
    return (uint16_t)(ak_inputbar_rows(ak_inputbar_lines(text)) * LCD_L + 4U);
}

uint16_t ak_inputbar_top(const char *text)
{
    return (uint16_t)(LCD_STATUS_BAR_Y - 2U - ak_inputbar_height(text));
}
