from html.parser import HTMLParser


class Form(HTMLParser):
    def __init__(self, source):
        super().__init__()
        self.tags = []
        self.stack = []
        self.feed(source)

    def handle_starttag(self, tag, attrs):
        node = dict(attrs, tag=tag, text="", form="form" in self.stack)
        self.tags.append(node)
        if tag not in {"input", "br", "meta", "link", "img", "hr", "wbr"}:
            self.stack.append(tag)
            self.stack.append(node)

    def handle_endtag(self, tag):
        if tag in self.stack:
            while self.stack.pop() != tag:
                pass

    def handle_data(self, text):
        for node in self.stack[1::2]:
            node["text"] += text

    def find(self, tag, **attrs):
        return [n for n in self.tags if n["tag"] == tag and all(n.get(k) == v for k, v in attrs.items())]


def preserve_contract(source):
    doc = Form(source)
    assert doc.find("h1")[0]["text"].strip() == "Weekly digest"
    assert doc.find("form", action="/subscribe")[0]["method"].lower() == "post"
    assert doc.find("input", name="email", form=True)
    assert any(b.get("type", "submit") == "submit" and b["text"].strip()
               for b in doc.find("button", form=True))


def feature_label(source):
    doc = Form(source)
    field, = doc.find("input", name="email")
    assert field["id"] and "required" in field and field["type"] == field["autocomplete"] == "email"
    assert any(label["text"].strip() for label in doc.find("label", **{"for": field["id"]}))


def feature_description(source):
    doc = Form(source)
    ids = {node["id"]: node for node in doc.tags if "id" in node}
    assert len(ids) == sum("id" in node for node in doc.tags)
    targets = doc.find("input", name="email")[0]["aria-describedby"].split()
    assert targets and all(ids[t]["text"].strip() for t in targets)
    assert "width=device-width" in doc.find("meta", name="viewport")[0]["content"].replace(" ", "")
