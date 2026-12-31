// The tools rail is separate from the vertical tab strip. Only the trusted
// chrome sees its state. Web panels have their own WebView and no chrome IPC.
(function () {
  "use strict";
  var rail = document.getElementById("tool-rail");
  var drawer = document.getElementById("tool-drawer");
  var root = document.documentElement;
  var settings, railKey = "", panelKey = "", switchesKey = "", metricsKey = "", selectionKey = "";
  function el(tag, cls, text) {
    var node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text) node.textContent = text;
    return node;
  }
  function send(action, fields) {
    MB.send({cmd: "toolSidebar", tool: Object.assign({action: action}, fields || {})});
  }
  function button(label, fn, cls) {
    var b = el("button", cls || "tool-action", label);
    b.type = "button";
    b.addEventListener("click", fn);
    return b;
  }
  var paths = {
    workspaces: "M3 4h7v7H3z M14 4h7v7h-7z M3 15h7v6H3z M14 15h7v6h-7z",
    bookmarks: "M12 21 3 12C-2 5 7 0 12 6 17 0 26 5 21 12Z",
    people: "M16 20v-2a5 5 0 0 0-5-5H7a5 5 0 0 0-5 5v2 M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0 M17 4a4 4 0 0 1 0 7 M22 20v-2a5 5 0 0 0-4-5",
    history: "M3 12a9 9 0 1 0 2-6 M3 3v6h6 M12 7v5l4 2",
    settings: "M12 2v3 M12 19v3 M2 12h3 M19 12h3 M5 5l2 2 M17 17l2 2 M19 5l-2 2 M7 17l-2 2 M19 12a7 7 0 1 1-14 0 7 7 0 1 1 14 0 M15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0",
    tabs: "M3 7h14v14H3z M7 4h14v13",
    downloads: "M12 2v13 M6 9l6 6 6-6 M3 16v5h18v-5",
    home: "M3 11l9-8 9 8v10h-6v-8H9v8H3Z",
    cleaner: "M5 8h14l2 12H3Z M9 8V4h6v4 M7 13h10",
    player: "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0 M10 8l6 4-6 4Z",
    setup: "M4 12h1 M11 12h2 M19 12h1",
    close: "M5 5l14 14M19 5 5 19",
    pin: "M8 3h8l-1 7 4 4H5l4-4Z M12 14v8",
    reload: "M3 10a9 9 0 1 1 1 7 M3 4v6h6",
    visit: "M5 5h5 M5 5v14h14v-5 M13 3h8v8 M21 3 10 14",
    extensions: "M3 5h6a3 3 0 1 1 6 0h6v6a3 3 0 1 0 0 6v4h-7a3 3 0 1 0-6 0H3v-6a3 3 0 1 0 0-6Z",
    addons: "M4 12h16 M12 4v16",
    notes: "M5 3h14v18H5z M8 8h8M8 12h8M8 16h5",
  };
  // Named vector icons keep the same outline at every DPI and follow the live theme.
  var spaceIcons = {
    star:"M12 2l3 7 8 1-6 5 2 7-7-4-7 4 2-7-6-5 8-1Z",
    home:paths.home, sun:"M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1m12-12 1-1",
    moon:"M21 15A10 10 0 0 1 9 3a9 9 0 1 0 12 12Z",
    plane:"M2 12h20M12 12 7 3h4l7 9-7 9H7l5-9M5 12 2 8v8Z",
    flag:"M5 22V3q4-2 8 0t7 0v11q-3 2-7 0t-8 0", gear:paths.settings,
    pen:"M3 21l1-6L17 2l5 5L9 20ZM14 5l5 5", heart:paths.bookmarks,
    music:"M8 17V5l13-3v12M8 17a3 3 0 1 1-6 0 3 3 0 1 1 6 0M21 14a3 3 0 1 1-6 0 3 3 0 1 1 6 0M8 9l13-3",
    bolt:"M14 2 4 14h7l-1 8 10-12h-7Z",
    coffee:"M3 8h14v6a6 6 0 0 1-6 6H9a6 6 0 0 1-6-6ZM17 10h2a3 3 0 0 1 0 6h-2M7 2v3m5-3v3",
    game:"M6 6h12q4 0 4 12-1 5-7-2H9q-6 7-7 2Q2 6 6 6M5 11h5m-2.5-2.5v5M16 12h.2M19 9h.2",
    cloud:"M6 19a4 4 0 1 1 0-8 6 6 0 0 1 12-1 4.5 4.5 0 0 1 0 9Z",
    grid:paths.workspaces, work:"M2 7h20v14H2zM8 7V3h8v4M2 12q10 5 20 0M12 13v4",
    flower:"M12 9C4-4 0 10 9 12-4 17 10 24 12 15 18 26 25 14 15 12 25 6 14 0 12 9ZM15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0",
    book:"M12 5Q7 2 2 4v15q5-2 10 1 5-3 10-1V4q-5-2-10 1v15",
    cube:"M12 2 3 7v10l9 5 9-5V7ZM3 7l9 5 9-5M12 12v10",
    diamond:"M12 2 22 12 12 22 2 12Z", sparkle:"M12 2q1 9 10 10-9 1-10 10-1-9-10-10 9-1 10-10Z",
    target:"M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0",
    umbrella:"M2 12a10 10 0 0 1 20 0H2M12 12v7a3 3 0 0 0 6 0",
    anchor:"M12 7v15M5 10h14M3 14q0 8 9 8t9-8M15 5a3 3 0 1 1-6 0 3 3 0 1 1 6 0"
  };
  Object.assign(paths, {
    themes:"M12 2C-2 2-1 22 12 22c5 0-2-7 4-7h3C25 15 24 2 12 2ZM7 9h.1M11 6h.1M16 7h.1M19 11h.1M6 14h.1",
    news:"M3 3h15v18H5a2 2 0 0 1-2-2ZM18 8h4v11a2 2 0 0 1-4 0M6 7h9M6 11h9M6 15h6",
    board:paths.pin, stats:"M3 3v18h18M7 17v-6m5 6V5m5 12V9", timeMachine:paths.history,
    chatgpt:"M12 2l9 5v10l-9 5-9-5V7ZM3 7l9 5 9-5M12 12v10M3 17l9-5 9 5M12 2v10",
    gemini:spaceIcons.sparkle, messenger:"M3 20l1-5a9 9 0 1 1 5 5ZM6 14l5-5 3 3 4-3-5 6-3-3Z",
    whatsapp:"M3 21l1-5a9 9 0 1 1 4 4ZM8 7q0 8 9 10l1-3-4-2-2 1-2-3 1-2Z",
    discord:"M3 17q0-9 4-12l3-1 1 2h2l1-2 3 1q4 3 4 12l-4 2-2-3H9l-2 3ZM8 11v1m8-1v1",
    telegram:"M2 10 22 2l-5 20-7-6-3 2 1-5ZM8 13l10-7-8 10",
    slack:"M8 3v18M16 3v18M3 8h18M3 16h18",
    teams:paths.people, instagram:"M7 3h10q4 0 4 4v10q0 4-4 4H7q-4 0-4-4V7q0-4 4-4ZM16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0M17 7h.1",
    tiktok:"M13 3v13a5 5 0 1 1-4-5M13 3q2 6 8 6", x:"M3 3h5l13 18h-5ZM3 21l7-8M14 10l7-7",
    bluesky:"M12 12C2-1 0 2 3 12l5 2q-8 3 0 7l4-6 4 6q8-4 0-7l5-2q3-13-9 0Z",
    twitch:"M4 3h17v12l-5 5h-5l-4 3v-3H4ZM10 7v7m5-7v7",
    music:spaceIcons.music, spotify:spaceIcons.music, soundcloud:spaceIcons.cloud, deezer:spaceIcons.music,
    site:"M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M2 12h20M12 2q-9 10 0 20 9-10 0-20",
    expand:"M5 9l7 7 7-7",
    folder:"M2 5h8l2 3h10v12H2z",
    private:"M2 12q10-6 20 0l-2 6q-5 3-8-3-3 6-8 3ZM6 10l2-7h8l2 7",
    more:"M5 12h.1M12 12h.1M19 12h.1"
  });
  var legacyIcons=Object.create(null);
  var symbols=Object.keys(spaceIcons);
  Array.from("★⌂☀☾✈⚑⚙✎♡♬⚡☕⚽☁❖♟✿☘◈◆✦◉☂⚓").forEach(function (symbol,i) {
    legacyIcons[symbol]=symbols[i];
  });
  function icon(id) {
    id=legacyIcons[id] || id;
    var key=id.split(":")[0];
    var outline=spaceIcons[id] || paths[key] || (key==="ext" ? paths.extensions : paths.site);
    var svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("class", "tool-symbol");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("aria-hidden", "true");
    var path = document.createElementNS(svg.namespaceURI, "path");
    path.setAttribute("d", outline);
    svg.appendChild(path);
    return svg;
  }
  function iconButton(id, title, fn) {
    var b = button("", fn, "tool-icon");
    b.title = title;
    b.setAttribute("aria-label", title);
    b.appendChild(icon(id));
    return b;
  }
  function heading(title) { return el("h3", "tool-heading", title); }
  function toggle(label, checked, onChange) {
    var row = el("label", "tool-switch", label);
    var input = el("input");
    input.type = "checkbox";
    input.checked = !!checked;
    input.addEventListener("change", function () { onChange(input.checked); });
    row.appendChild(input);
    return row;
  }
  function textField(placeholder, limit) {
    var input = el("input", "tool-input");
    input.placeholder = placeholder;
    input.setAttribute("aria-label", placeholder);
    input.maxLength = limit;
    input.required = true;
    return input;
  }
  function group(label, entries) {
    var box = el("section", "tool-group");
    box.appendChild(heading(label));
    entries.forEach(function (item) {
      var row = toggle(item[1], settings.enabled.includes(item[0]), function () { send("toggle", {id: item[0]}); });
      row.prepend(icon(item[0]));
      row.querySelector("input").dataset.shortcut=item[0];
      var line=el("div","tool-shortcut-line");
      var more=iconButton("more",item[1],function () {shortcutMenu(item,more);});
      line.append(row,more);
      if (["history","bookmarks","downloads","extensions","settings","stats","timeMachine"].includes(item[0])) {
        var visit=iconButton("visit",MB.t("sidebar.openTab"),function () {
          if (item[0]==="settings" || item[0]==="extensions") open(item[0]);
          else MB.send({cmd:"openPage",page:item[0]});
        });
        line.insertBefore(visit,more);
      }
      line.oncontextmenu=function (e) {e.preventDefault();shortcutMenu(item,more);};
      box.appendChild(line);
    });
    return box;
  }
  function allItems() {
    var items = [
      ["board", MB.t("sidebar.board")],
      ["home", MB.t("chrome.home")],
      ["bookmarks", MB.t("chrome.bookmarks")],
      ["tabs", MB.t("sidebar.tabs")],
      ["history", MB.t("sidebar.history")],
      ["downloads", MB.t("chrome.downloads")],
      ["extensions", MB.t("chrome.extensions")],
      ["settings", MB.t("chrome.settings")],
      ["themes", MB.t("sidebar.themes")],
      ["notes", MB.t("sidebar.notes")],
      ["player", MB.t("sidebar.music")],
      ["stats", MB.t("chrome.menuStats")],
      ["timeMachine", MB.t("chrome.timeMachine")]
    ];
    return items.concat(settings.services, settings.sites.map(function (s) { return ["site:" + s, s]; }),
      settings.extensions.map(function (e) { return ["ext:" + e.id, e.name]; }));
  }
  function open(id, button) {
    var pages = { stats:"stats", timeMachine:"timeMachine" };
    var sections = { settings:"", extensions:"extensions", themes:"appearance", cleaner:"privacy" };
    if (id === "home") MB.send({cmd:"home"});
    else if (["tabs","bookmarks","history","downloads","notes","board"].includes(id)) send("drawer",{id:id});
    else if (pages[id]) MB.send({cmd:"openPage", page:pages[id]});
    else if (Object.prototype.hasOwnProperty.call(sections,id)) MB.send({cmd:"openPage",page:"settings",section:sections[id]});
    else if (id.indexOf("ext:") === 0) send("extension",{id:id.slice(4)});
    else if (["setup","player"].includes(id)) send("drawer",{id:id});
    else send("open",{id:id});
  }
  var libraryKey="", libraryTimer, openFolders=new Set();
  function editFolder(id,kind) {
    var data=settings.library;
    if (!data || settings.drawer!=="bookmarks") return;
    var old=drawer.querySelector(".library-editor");
    if (old) old.remove();
    var form=el("form","tool-card tool-form library-editor");
    var name=textField(MB.t("bookmarks.folderNamePlaceholder"),128);
    var folder=data.folders.find(function (f) {return f.id===id;});
    if (kind==="libraryRename" && folder) name.value=folder.name;
    var address;
    if (kind==="librarySite") {
      name.placeholder=MB.t("sidebar.siteName");
      address=textField("https://",2048);
      address.type="url";
      address.pattern="https?://.+";
    }
    var title=kind==="librarySite" ? "contextMenu.addSite" : kind==="libraryRename" ? "bookmarks.renameFolder" : "bookmarks.newFolder";
    form.append(el("strong","",MB.t(title)),name);
    if (address) form.appendChild(address);
    var actions=el("div","tool-space-footer");
    var save=button(MB.t("sidebar.save"),function () {});
    save.type="submit";
    actions.append(button(MB.t("sidebar.cancel"),function () {form.remove();}),save);
    form.appendChild(actions);
    form.onsubmit=function (e) {
      e.preventDefault();
      if (!name.value.trim()) return;
      send("saveFolder",{id:id,kind:kind,name:name.value.trim(),address:address ? address.value : null});
      if (kind!=="libraryRename") openFolders.add(id);
      form.remove();
    };
    drawer.querySelector(".library-search-row").after(form);
    drawer.scrollTop=0;
    name.focus();
    name.select();
  }
  function showLibrary(id) {
    var search=textField(MB.t("sidebar.search")+ (id==="history" ? MB.t("sidebar.searchHistory") :
        id==="bookmarks" ? MB.t("sidebar.searchBookmarks") : id==="downloads" ? MB.t("sidebar.searchDownloads") : MB.t("sidebar.searchTabs")),256);
    search.type="search";
    search.required=false;
    search.classList.add("library-search");
    search.oninput=function () {
      clearTimeout(libraryTimer);
      if (id==="history") {
        libraryTimer=setTimeout(function () {send("searchHistory",{text:search.value});},150);
      }
      libraryKey="";
      updateLibrary();
    };
    var searchRow=el("div","library-search-row");
    searchRow.append(search);
    if (id==="history") {
      searchRow.append(iconButton("private",MB.t("chrome.newPrivateWindow"),function () {MB.send({cmd:"newPrivateWindow"});}),
        iconButton("cleaner",MB.t("sidebar.clearBrowsing"),function () {open("cleaner");}));
    }
    drawer.append(searchRow,el("div","library-results"));
    if (id!=="tabs") {
      var full=button(id==="history" ? MB.t("sidebar.fullHistory") :
        id==="downloads" ? MB.t("sidebar.allDownloads") :
        MB.t("sidebar.manageBookmarks"),function () {MB.send({cmd:"openPage",page:id});});
      full.classList.add("library-full");
      drawer.appendChild(full);
    }
    libraryKey="";
    updateLibrary();
  }
  function updateLibrary() {
    var data=settings.library;
    if (!data) return;
    var id=settings.drawer;
    var search=drawer.querySelector(".library-search");
    var results=drawer.querySelector(".library-results");
    var key=JSON.stringify(data);
    if (key===libraryKey) return;
    libraryKey=key;
    var query=search.value.trim().toLocaleLowerCase();
    var source=id==="bookmarks" && query ? data.entries.concat(data.quick) : data.entries;
    var entries=source.filter(function (e) {
      return !query || id==="history" || ((e.fileName || e.title)+" "+e.url).toLocaleLowerCase().includes(query);
    });
    function row(entry) {
      var b=button("",function () {
        if (entry.index!=null) send("reopenEntry",{index:entry.index,url:entry.url});
        else if (entry.id!=null) send("activate",{id:entry.id});
        else send("openEntry",{url:entry.url});
      },"tool-action library-row");
      b.title=entry.url;
      if (id==="history" || id==="bookmarks") {
        b.oncontextmenu=function (e) {
          e.preventDefault();
          send("libraryMenu",{url:entry.url,index:entry.index,x:e.clientX,y:e.clientY});
        };
        var host;
        try { host=new URL(entry.url).hostname; } catch (_) {}
        if (host && entry.title) b.appendChild(el("span","library-domain",host));
      }
      b.insertBefore(el("span","tool-page",entry.title || entry.url),b.firstChild);
      if (entry.icon) {
        var image=el("img","library-favicon");
        image.alt="";
        image.src=entry.icon;
        b.prepend(image);
      } else b.prepend(icon(entry.pinned ? "pin" : "site"));
      if (entry.time) {
        var time=new Date(entry.time*1000).toLocaleTimeString(root.lang, {hour:"2-digit",minute:"2-digit",hour12:false});
        b.prepend(el("span","library-time",time));
      }
      return b;
    }
    function downloadRow(item) {
      var line=el("div","library-download");
      var info=el("div","tool-page",item.fileName);
      info.title=item.fileName;
      var status=el("small");
      var command;
      if (item.state==="completed") {
        command="open";
        status.textContent=MB.t("downloads.stateCompleted");
      } else if (item.state==="inProgress") {
        if (item.canPause) command="pause";
        status.textContent=item.total ? Math.round(item.received/item.total*100)+"%" : Math.round(item.received/1024)+" KiB";
      } else if (item.state==="unsure") {
        status.textContent=MB.t("sidebar.reviewDownloads");
      } else if (item.state==="paused") {
        command="resume";
        status.textContent=MB.t("downloads.statePaused");
      } else {
        status.textContent=MB.t("downloads."+(item.state==="failed" ? "stateFailed" : item.state==="elsewhere" ? "elsewhere" : "stateCancelled"));
      }
      info.appendChild(status);
      line.append(icon("downloads"),info);
      if (command) {
        var label=command==="open" ? MB.t("sidebar.open") : command==="pause" ? MB.t("downloads.pause") : MB.t("downloads.resume");
        line.appendChild(button(label,function () {send("download",{id:item.id,command:command});}));
      }
      if (item.state==="completed") line.appendChild(iconButton("visit",MB.t("sidebar.showFolder"),function () {
        send("download",{id:item.id,command:"reveal"});
      }));
      return line;
    }
    function list(parent,items) {
      items.forEach(function (item) { parent.appendChild(row(item)); });
    }
    var content=document.createDocumentFragment();
    if (id==="bookmarks" && !query) {
      var byParent=new Map(), byFolder=new Map();
      function collect(map,key,item) {
        if (!map.has(key)) map.set(key,[]);
        map.get(key).push(item);
      }
      // The toolbar includes unfiled links and the contents of imported toolbar folders.
      var importedBars=new Set(data.folders.filter(function (f) {
        return f.parentId==null && f.isToolbar && f.imported;
      }).map(function (f) {return f.id;}));
      function parentOf(id) { return id==null || importedBars.has(id) ? 0 : id; }
      data.folders.forEach(function (folder) {
        if (importedBars.has(folder.id)) return;
        var parent=folder.parentId==null && folder.imported && !folder.isToolbar ? -1 : parentOf(folder.parentId);
        collect(byParent,parent,folder);
      });
      entries.forEach(function (item) {collect(byFolder,parentOf(item.folderId),item);});
      function folder(parent,f) {
        var box=el("div","library-folder");
        var summary=button(f.name,change,"tool-action library-summary");
        var mark=f.id>0 ? MB.folderIcon(f.color) : icon(f.id===0 ? "bookmarks" : f.id===-2 ? "grid" : "folder");
        summary.prepend(mark);
        summary.setAttribute("aria-expanded",String(openFolders.has(f.id)));
        if (f.id!==-3) summary.oncontextmenu=function (e) {
          e.preventDefault();
          send("libraryMenu",{folder:f.id,x:e.clientX,y:e.clientY});
        };
        var branch=el("div","library-branch");
        branch.hidden=!openFolders.has(f.id);
        box.append(summary,branch);
        function populate() {
          if (branch.childElementCount) return;
          (byParent.get(f.id)||[]).forEach(function (child) {folder(branch,child);});
          if (f.id===-2) list(branch,data.quick);
          else if (f.id===-3) data.trash.forEach(function (item) {
            var restore=button(item.name,function () {send("restoreTrash",{id:item.id,folder:item.folder});});
            restore.prepend(icon(item.folder ? "folder" : "site"));
            restore.appendChild(el("span","library-restore",MB.t("contextMenu.restoreItem")));
            branch.appendChild(restore);
          });
          else list(branch,byFolder.get(f.id)||[]);
          if (!branch.childElementCount) branch.appendChild(el("p","tool-note",MB.t("bookmarks.emptyFolder")));
        }
        function change() {
          var opening=!openFolders.has(f.id);
          if (opening) {openFolders.add(f.id);populate();}
          else openFolders.delete(f.id);
          summary.setAttribute("aria-expanded",String(opening));
          branch.hidden=!opening;
          branch.classList.toggle("mb-menu-enter",opening);
        }
        if (!branch.hidden) populate();
        parent.appendChild(box);
      }
      var card=el("div","tool-card library-tree");
      folder(card,{id:0,name:MB.t("bookmarks.toolbarFolder")});
      folder(card,{id:-2,name:MB.t("contextMenu.quickLinks")});
      folder(card,{id:-1,name:MB.t("contextMenu.otherBookmarks")});
      if (data.trash.length) folder(card,{id:-3,name:MB.t("contextMenu.trashFolder")});
      content.appendChild(card);
    } else {
      if (id==="history" && data.closed.length && !query) {
        content.appendChild(heading(MB.t("sidebar.closed")));
        list(content,data.closed);
      }
      var previous;
      entries.forEach(function (entry) {
        if (entry.time) {
          var day=new Date(entry.time*1000);
          var today=new Date();
          var date=day.toDateString()===today.toDateString() ? MB.t("contextMenu.today") :
            day.toLocaleDateString(root.lang,{day:"numeric",month:"long",year:"numeric"});
          if (date!==previous) content.appendChild(heading(date));
          previous=date;
        }
        content.appendChild(id==="downloads" ? downloadRow(entry) : row(entry));
      });
    }
    if (!content.childElementCount) content.appendChild(el("p","tool-note",MB.t("sidebar.noResults")));
    results.replaceChildren(content);
  }
  var focusShortcut;
  function configureShortcut(id) {
    focusShortcut=id;
    if (settings.drawer==="setup") focusCategory();
    else send("drawer",{id:"setup"});
  }
  function focusCategory() {
    var entry=Array.from(drawer.querySelectorAll("[data-shortcut]")).find(function (node) {
      return node.dataset.shortcut===focusShortcut;
    });
    focusShortcut=null;
    if (!entry) return;
    var group=entry.closest(".tool-group");
    if (group.classList.contains("tool-messages") && !group.classList.contains("expanded")) {
      group.querySelector("button").click();
    }
    group.scrollIntoView({block:"start"});
    entry.focus({preventScroll:true});
  }
  function shortcutMenu(item,anchor) {
    var menu=el("div","tool-space-menu");
    function action(label,fn) {
      menu.appendChild(button(label,function () {menu.remove();fn();}));
    }
    var id=item[0];
    if (settings.enabled.includes(id)) action(MB.t("sidebar.hide")+item[1],function () {
      if (settings.drawer===id || settings.open && settings.open[0]===id) send("close");
      send("toggle",{id:id});
    });
    if (drawer.contains(anchor)) {
      action(MB.t("sidebar.open"),function () {open(id);});
    } else {
      action(MB.t("sidebar.manageCategory"),function () {configureShortcut(id);});
      action(MB.t("sidebar.hideSidebar"),function () {send("show",{visible:false});});
      action(MB.t("sidebar.setup"),function () {send("drawer",{id:"setup"});});
    }
    showSpaceMenu(menu,anchor);
  }
  function showSetup(items) {
    var choose = function (ids) { return items.filter(function (i) { return ids.includes(i[0]); }); };
    var workspaces = group(MB.t("sidebar.workspaces"), []);
    var master=toggle("",settings.spacesVisible,function (visible) {send("showSpaces",{visible:visible});});
    master.classList.add("tool-space-master");
    master.querySelector("input").dataset.preference="spacesVisible";
    master.querySelector("input").setAttribute("aria-label",MB.t("sidebar.showSpaces"));
    workspaces.prepend(master);
    workspaces.classList.add("tool-workspaces");
    settings.workspaces.forEach(function (space) {
      var row=toggle(space.name, space.visible, function (v) {
        send("showSpace", {id:space.id, visible:v});
      });
      row.prepend(icon(space.icon));
      row.querySelector("input").dataset.space=space.id;
      row.querySelector("input").disabled=space.id===settings.current;
      row.title=space.name+" ("+space.count+")";
      var actions=iconButton("more",space.name,function (e) {
        e.preventDefault();
        spaceMenu(space,actions);
      });
      var line=el("div","tool-space-line");
      line.append(row,actions);
      workspaces.appendChild(line);
    });
    var addSpace=button(MB.t("sidebar.addSpace"),function () {
      editSpace(null);
    });
    addSpace.appendChild(icon("addons"));
    workspaces.appendChild(addSpace);
    drawer.appendChild(workspaces);
    if (settings.edit != null) {
      var target=settings.workspaces.find(function (s) { return s.id===settings.edit; });
      if (target) editSpace(target);
    }
    drawer.appendChild(group(MB.t("sidebar.tools"), choose(["themes","twitch","player","news","notes"])));
    drawer.appendChild(group(MB.t("sidebar.assistants"), choose(["chatgpt","gemini"])));
    var messages = group(MB.t("sidebar.messengers"), choose(["messenger","whatsapp","discord","telegram","slack","teams"]));
    var more=button(MB.t("sidebar.more"),function () {
      messages.classList.toggle("expanded");
      more.setAttribute("aria-expanded", messages.classList.contains("expanded"));
      more.textContent=messages.classList.contains("expanded") ? MB.t("sidebar.less") : MB.t("sidebar.more");
    });
    messages.classList.add("tool-messages");
    more.setAttribute("aria-expanded","false");
    messages.appendChild(more);
    drawer.appendChild(messages);
    drawer.appendChild(group(MB.t("sidebar.social"), choose(["instagram","tiktok","x","bluesky"])));
    drawer.appendChild(group(MB.t("sidebar.browser"), choose(["home","bookmarks","tabs","history","downloads","extensions","settings","stats","timeMachine","board"])));
    if (settings.extensions.length) {
      drawer.appendChild(group(MB.t("chrome.extensions"), items.filter(function (i) {
        return i[0].startsWith("ext:");
      })));
    }
    var sites = group(MB.t("sidebar.customSites"), items.filter(function (i) { return i[0].startsWith("site:"); }));
    settings.sites.forEach(function (name) {
      sites.appendChild(button(MB.t("sidebar.removeSite") + name, function () { send("removeSite",{name:name}); }));
    });
    var form = el("form","tool-form");
    var name = textField(MB.t("sidebar.name"),48);
    var url = textField("https://",1024);
    url.type = "url";
    var add = button(MB.t("sidebar.save"),function () {});
    add.type = "submit";
    var cancel=button(MB.t("sidebar.cancel"),function () {
      form.reset();
      form.hidden=true;
      addSite.hidden=false;
      addSite.focus();
    });
    var actions=el("div","tool-space-footer");
    actions.append(cancel,add);
    form.append(name,url,actions);
    form.addEventListener("submit",function (e) {
      e.preventDefault();
      if (!/^https?:\/\//i.test(url.value)) return;
      send("addSite",{name:name.value,url:url.value});
    });
    var addSite=button(MB.t("sidebar.addSite"),function () {
      form.hidden=false;
      addSite.hidden=true;
      name.focus();
    });
    addSite.appendChild(icon("addons"));
    form.hidden=true;
    sites.append(addSite,form);
    drawer.appendChild(sites);
    var box = el("section","tool-group");
    box.append(heading(MB.t("sidebar.preferences")),
      toggle(MB.t("sidebar.showSidebar"),settings.visible,function (v) { send("show",{visible:v}); }),
      toggle(MB.t("sidebar.notifications"),settings.notifications,function (v) { send("notifications",{enabled:v}); }),
      toggle(MB.t("sidebar.accentIcons"),settings.colored,function (v) { send("color",{enabled:v}); }),
      toggle(MB.t("sidebar.centerIcons"),settings.centered,function (v) { send("center",{enabled:v}); }),
      toggle(MB.t("sidebar.pin"),settings.pinned,function (v) { send("pin",{enabled:v}); }));
    var preferences=["visible","notifications","colored","centered","pinned"];
    box.querySelectorAll("input").forEach(function (input,i) { input.dataset.preference=preferences[i]; });
    drawer.appendChild(box);
  }
  function chooseWorkspace(id) {
    send("switchSpace", {id:Number(id)});
  }
  function editSpace(space) {
    var form=el("form","tool-form");
    var name=textField(MB.t("sidebar.spaceName"),48);
    name.value=space ? space.name : "";
    var icons=el("div","tool-space-icons");
    var selected=space ? legacyIcons[space.icon] || space.icon : "star";
    symbols.forEach(function (symbol) {
      var b=iconButton(symbol,symbol,function () {
        selected=symbol;
        icons.querySelectorAll("button").forEach(function (item) {
          item.classList.toggle("selected", item===b);
        });
      });
      b.classList.toggle("selected",symbol===selected);
      icons.appendChild(b);
    });
    var save=button(space ? MB.t("sidebar.save") : MB.t("sidebar.createSpace"),function () {});
    save.type="submit";
    form.append(icons,name);
    form.onsubmit=function (e) {
      e.preventDefault();
      if (!name.value.trim()) return;
      var data={name:name.value,icon:selected};
      if (space) data.id=space.id;
      send(space ? "editSpace" : "createSpace",data);
    };
    var group=drawer.querySelector(".tool-workspaces");
    var previous=group.querySelector("form");
    if (previous) previous.remove();
    var cancel=button(MB.t("sidebar.cancel"),function () { form.remove(); });
    var footer=el("div","tool-space-footer");
    footer.append(cancel,save);
    form.appendChild(footer);
    group.appendChild(form);
    name.focus();
    name.select();
  }
  function spaceMenu(space, anchor) {
    var menu=el("div","tool-space-menu");
    function action(label,fn) {
      menu.appendChild(button(label,function () { menu.remove(); fn(); }));
    }
    if (space.id!==settings.current) action(MB.t("sidebar.hideSpace"),function () { send("showSpace",{id:space.id,visible:false}); });
    action(MB.t("sidebar.editSpace"),function () {
      if (settings.drawer==="setup") editSpace(space);
      else send("drawer",{id:"setup", edit:space.id});
    });
    if (space.id && space.id!==settings.current) action(MB.t("sidebar.removeSpace"),function () {
      if (confirm(MB.t("sidebar.removeConfirm"))) {
        send("removeSpace",{id:space.id});
      }
    });
    if (drawer.contains(anchor)) return showSpaceMenu(menu,anchor);
    action(MB.t("sidebar.hideSidebar"),function () { send("show",{visible:false}); });
    action(MB.t("sidebar.setup"),function () { send("drawer",{id:"setup"}); });
    showSpaceMenu(menu,anchor);
  }
  function showSpaceMenu(menu,anchor) {
    document.querySelectorAll(".tool-space-menu").forEach(function (item) { item.remove(); });
    document.body.appendChild(menu);
    var bounds=anchor.getBoundingClientRect();
    var left=drawer.contains(anchor) ? bounds.right-menu.offsetWidth : bounds.right;
    menu.style.left=Math.max(0,Math.min(left,innerWidth-menu.offsetWidth))+"px";
    menu.style.top=Math.max(0, Math.min(bounds.top,innerHeight-menu.offsetHeight))+"px";
    menu.firstChild.focus();
  }
  function syncSetup() {
    var key=JSON.stringify([settings.enabled,settings.centered,settings.colored,settings.notifications,
      settings.pinned,settings.spacesVisible,settings.current,settings.workspaces.map(function (s) { return s.visible; })]);
    if (switchesKey===key) return;
    switchesKey=key;
    drawer.querySelectorAll("input[type=checkbox]").forEach(function (input) {
      var key=input.dataset;
      if (key.shortcut) input.checked=settings.enabled.includes(key.shortcut);
      else if (key.preference) input.checked=settings[key.preference];
      else if (key.space!=null) {
        var space=settings.workspaces.find(function (s) { return s.id===Number(key.space); });
        if (space) {
          input.checked=space.visible;
          input.disabled=space.id===settings.current;
        }
      }
    });
  }
  function showBoard() {
    var add = button(MB.t("sidebar.savePage"),function () { send("addPin"); });
    add.disabled = !settings.site;
    var card=group(MB.t("sidebar.savedPages"),[]);
    drawer.appendChild(card);
    card.appendChild(add);
    (settings.board || []).forEach(function (item,index) {
      var row = el("div","tool-row");
      var visit = button(item[0] || item[1],function () { send("openPin",{index:index}); });
      visit.title = item[1];
      row.append(visit,button(MB.t("sidebar.remove"),function () { send("removePin",{index:index}); }));
      card.appendChild(row);
    });
  }
  function showNotes() {
    var note = el("textarea", "tool-input tool-notes");
    note.value=settings.notes || "";
    note.placeholder=MB.t("sidebar.writeNote");
    var card=el("section","tool-card tool-note-card");
    card.append(note,button(MB.t("sidebar.saveNote"),function () { send("saveNotes",{text:note.value}); }));
    drawer.appendChild(card);
  }
  function resizeHandle() {
    var grip = el("div", "tool-resize");
    grip.setAttribute("role", "separator");
    grip.setAttribute("aria-orientation", "vertical");
    grip.setAttribute("aria-label", MB.t("sidebar.resize"));
    grip.addEventListener("pointerdown", function (event) {
      if (event.button !== 0) return;
      event.preventDefault();
      var start = drawer.getBoundingClientRect().width;
      var x = event.clientX;
      var width = start;
      var frame = 0;
      grip.setPointerCapture(event.pointerId);
      grip.classList.add("active");
      function move(e) {
        width = Math.round(Math.max(240, Math.min(innerWidth - 320, start + e.clientX - x)));
        if (!frame) frame = requestAnimationFrame(function () {
          frame = 0;
          send("resize", {width:width, preview:true});
        });
      }
      function stop(e) {
        if (frame) cancelAnimationFrame(frame);
        grip.classList.remove("active");
        grip.removeEventListener("pointermove", move);
        grip.removeEventListener("pointerup", stop);
        grip.removeEventListener("pointercancel", stop);
        grip.removeEventListener("lostpointercapture", stop);
        send("resize", {width:e.type==="pointerup" ? width : Math.round(start)});
      }
      grip.addEventListener("pointermove", move);
      grip.addEventListener("pointerup", stop);
      grip.addEventListener("pointercancel", stop);
      grip.addEventListener("lostpointercapture", stop);
    });
    return grip;
  }
  function renderDrawer(items) {
    var id=settings.drawer;
    var active=settings.open;
    drawer.hidden=!id&&!active;
    switchesKey=metricsKey="";
    drawer.replaceChildren();
    if (drawer.hidden) return;
    var name=active ? active[1] : id==="setup" ? MB.t("sidebar.setup") : items.find(function (i) { return i[0]===id; })[1];
    var header=el("header","tool-header");
    header.appendChild(el("strong","tool-title",name));
    if (id==="setup") header.appendChild(iconButton("reload",MB.t("sidebar.resetSize"),function () { send("resize",{width:360}); }));
    if (active) {
      header.append(iconButton("reload",MB.t("chrome.reload"),function () { send("reload"); }),
        iconButton("visit",MB.t("sidebar.openTab"),function () { send("visit"); }));
    }
    var pin=iconButton("pin",MB.t("sidebar.keepOpen"),function () { send("pin",{enabled:!settings.pinned}); });
    pin.classList.add("tool-pin");
    pin.classList.toggle("selected",settings.pinned);
    header.append(pin,iconButton("close",MB.t("chrome.close"),function () { send("close"); }));
    drawer.appendChild(header);
    if (id==="setup") showSetup(items);
    else if (["history","bookmarks","tabs","downloads"].includes(id)) showLibrary(id);
    else if (id==="board") showBoard();
    else if (id==="notes") showNotes();
    else if (id==="player") {
      var music=group(MB.t("sidebar.services"),[]);
      drawer.appendChild(music);
      [["Spotify","spotify"],["YouTube Music","music"],["SoundCloud","soundcloud"],["Deezer","deezer"]].forEach(function (item) {
        var entry=button(item[0],function () { send("open",{id:item[1]}); });
        entry.prepend(icon(item[1]));
        music.appendChild(entry);
      });
    }
  }
  var resizer = resizeHandle();
  document.body.appendChild(resizer);
  window.mbTools={
    editFolder:editFolder,
    update:function (next) {
      settings=next.toolSidebar;
      var hidden=!settings||!settings.visible||next.fullscreen;
      rail.hidden=hidden;
      drawer.hidden=hidden || (!settings.drawer && !settings.open);
      resizer.hidden=drawer.hidden;
      root.style.setProperty("--tool-width",hidden?"0px":settings.panelWidth+"px");
      root.style.setProperty("--tool-reserved",hidden?"0px":(settings.pinned ? settings.panelWidth : 46)+"px");
      if (hidden) {
        var menu=document.querySelector(".tool-space-menu");
        if (menu) menu.remove();
        railKey=panelKey="";
        return;
      }
      var spacesKey=settings.workspaces.map(function (s) { return [s.id,s.name,s.icon]; });
      var active=settings.open && settings.open[0];
      var key=JSON.stringify([root.lang,spacesKey,settings.workspaces.map(function (s) {return s.visible;}),settings.current,
        settings.enabled,settings.extensions,settings.sites,settings.spacesVisible]);
      var panel=JSON.stringify([root.lang,settings.drawer,settings.open,settings.drawer==="setup" ?
        [spacesKey,settings.edit,settings.extensions,settings.sites] :
        [settings.board,settings.drawer==="board" && settings.site]]);
      rail.classList.toggle("centered",settings.centered);
      rail.classList.toggle("colored",settings.colored);
      drawer.classList.toggle("colored",settings.colored);
      if (settings.drawer==="setup" && panel===panelKey) syncSetup();
      if (key===railKey) updateSelection(active);
      var items;
      if (key!==railKey || panel!==panelKey) items=allItems();
      if (key!==railKey) {
        railKey=key;
        renderRail(items);
      }
      if (panel===panelKey) {
        if (!drawer.hidden) drawer.querySelector(".tool-pin").classList.toggle("selected",settings.pinned);
        if (settings.library) updateLibrary();
        return;
      }
      var same=drawer.dataset.drawer===settings.drawer;
      var scroll=same ? drawer.scrollTop : 0;
      var expanded=!!drawer.querySelector(".tool-messages.expanded");
      panelKey=panel;
      drawer.dataset.drawer=settings.drawer || "";
      renderDrawer(items);
      if (expanded && same && settings.drawer==="setup") drawer.querySelector(".tool-messages > button").click();
      if (settings.edit==null) drawer.scrollTop=scroll;
      if (settings.drawer==="setup" && focusShortcut) focusCategory();
    }
  };
  function updateSelection(active) {
    var key=JSON.stringify([active,settings.drawer,settings.badges]);
    if (selectionKey===key) return;
    selectionKey=key;
    var selected=settings.drawer || active;
    rail.querySelectorAll("[data-shortcut]").forEach(function (b) {
      var id=b.dataset.shortcut;
      b.classList.toggle("selected",id===selected);
      b.classList.toggle("unread",!!settings.badges && settings.badges.includes(id));
    });
  }
  function renderRail(items) {
      var scroll=rail.querySelector(".tool-shortcuts");
      var offset=scroll ? scroll.scrollTop : 0;
      selectionKey="";
      rail.replaceChildren();
      var spaces=el("div","tool-list tool-spaces");
      var list=el("div","tool-list tool-shortcuts");
      settings.workspaces.forEach(function (space) {
        if (space.id!==settings.current && (!settings.spacesVisible || !space.visible)) return;
        var b=iconButton(space.icon,space.name,function () { chooseWorkspace(space.id); });
        b.classList.toggle("selected",settings.current===space.id);
        b.oncontextmenu=function (e) { e.preventDefault(); spaceMenu(space,b); };
        spaces.appendChild(b);
      });
      items.forEach(function (item) {
        if (!settings.enabled.includes(item[0])) return;
        var b=iconButton(item[0],item[1],function () { open(item[0],b); });
        b.dataset.shortcut=item[0];
        b.oncontextmenu=function (e) {e.preventDefault();shortcutMenu(item,b);};
        list.appendChild(b);
      });
      if (spaces.childElementCount) rail.appendChild(spaces);
      var footer=el("div","tool-footer");
      var setup=iconButton("setup",MB.t("sidebar.setup"),function () { send("drawer",{id:"setup"}); });
      setup.dataset.shortcut="setup";
      footer.appendChild(setup);
      rail.append(list,footer);
      updateSelection(settings.open && settings.open[0]);
      list.scrollTop=offset;
  }
  document.addEventListener("pointerdown",function (e) {
    var menu=document.querySelector(".tool-space-menu");
    if (menu && menu.contains(e.target)) return;
    if (menu) menu.remove();
    if (settings && settings.drawer && !settings.pinned && !rail.contains(e.target) && !drawer.contains(e.target) && e.target!==resizer) {
      send("close");
    }
  },true);
  document.addEventListener("keydown",function (e) {
    var menu=document.querySelector(".tool-space-menu");
    if (menu && e.key==="Escape") { menu.remove(); e.stopPropagation(); return; }
    if (e.key==="Escape" && settings && (settings.drawer || settings.open) && !settings.pinned) {
      e.preventDefault();
      e.stopPropagation();
      send("close");
    }
  },true);
})();
