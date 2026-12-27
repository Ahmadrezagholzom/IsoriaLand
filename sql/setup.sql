SET NAMES utf8mb4;
CREATE DATABASE IF NOT EXISTS village_game CHARACTER SET utf8mb4;
USE village_game;

CREATE TABLE Villages (
    Id        INT AUTO_INCREMENT PRIMARY KEY,
    Name      VARCHAR(50) NOT NULL UNIQUE,
    Capacity  INT NOT NULL DEFAULT 25 CHECK (Capacity > 0),
    Grade     INT NOT NULL DEFAULT 1 CHECK (Grade BETWEEN 1 AND 4),
    IdPlayers INT NULL,
    CreatedAt TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE Players (
    Id           INT AUTO_INCREMENT PRIMARY KEY,
    Username     VARCHAR(30) NOT NULL UNIQUE,
    PasswordHash VARCHAR(255) NOT NULL,
    Role         ENUM('player','group_admin','admin') NOT NULL DEFAULT 'player',
    Nickname     VARCHAR(50) NOT NULL,
    Xp           INT NOT NULL DEFAULT 0 CHECK (Xp >= 0),
    Level        INT AS (Xp DIV 100 + 1) VIRTUAL,
    IsOutlaw     BOOLEAN NOT NULL DEFAULT FALSE,
    IdVillages   INT NULL,
    Energy       DOUBLE NOT NULL DEFAULT 100,
    EnergyAt     TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    Gender       VARCHAR(6) NULL CHECK (Gender IN ('male','female')),
    Strength     INT NOT NULL DEFAULT 0,
    Dexterity    INT NOT NULL DEFAULT 0,
    Knowledge    INT NOT NULL DEFAULT 0,
    Stamina      INT NOT NULL DEFAULT 0,
    Job          VARCHAR(10) NULL,
    CreatedAt    TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (IdVillages) REFERENCES Villages(Id),
    CHECK (NOT (IsOutlaw AND IdVillages IS NOT NULL))
);
ALTER TABLE Villages ADD FOREIGN KEY (IdPlayers) REFERENCES Players(Id) ON DELETE SET NULL;

CREATE TABLE Resources (Id INT AUTO_INCREMENT PRIMARY KEY, Name VARCHAR(30) NOT NULL UNIQUE);
CREATE TABLE Animals   (Id INT AUTO_INCREMENT PRIMARY KEY, Name VARCHAR(20) NOT NULL UNIQUE);
CREATE TABLE Items     (Id INT AUTO_INCREMENT PRIMARY KEY, Name VARCHAR(40) NOT NULL UNIQUE);

CREATE TABLE Inventory (
    Id INT AUTO_INCREMENT PRIMARY KEY,
    IdPlayers INT NOT NULL, IdResources INT NOT NULL,
    Quantity INT NOT NULL DEFAULT 0 CHECK (Quantity >= 0),
    UNIQUE (IdPlayers, IdResources),
    FOREIGN KEY (IdPlayers) REFERENCES Players(Id) ON DELETE CASCADE,
    FOREIGN KEY (IdResources) REFERENCES Resources(Id)
);
CREATE TABLE Warehouse (
    Id INT AUTO_INCREMENT PRIMARY KEY,
    IdVillages INT NOT NULL, IdResources INT NOT NULL,
    Quantity INT NOT NULL DEFAULT 0 CHECK (Quantity >= 0),
    UNIQUE (IdVillages, IdResources),
    FOREIGN KEY (IdVillages) REFERENCES Villages(Id),
    FOREIGN KEY (IdResources) REFERENCES Resources(Id)
);
CREATE TABLE WarehouseLog (
    Id INT AUTO_INCREMENT PRIMARY KEY,
    IdWarehouse INT NOT NULL,
    OldQuantity INT NOT NULL, NewQuantity INT NOT NULL,
    ChangedAt TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (IdWarehouse) REFERENCES Warehouse(Id) ON DELETE CASCADE
);
CREATE TABLE Contributions (
    Id INT AUTO_INCREMENT PRIMARY KEY,
    IdPlayers INT NOT NULL, IdVillages INT NOT NULL, IdResources INT NOT NULL,
    Quantity INT NOT NULL CHECK (Quantity > 0),
    CreatedAt TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (IdPlayers) REFERENCES Players(Id) ON DELETE CASCADE,
    FOREIGN KEY (IdVillages) REFERENCES Villages(Id),
    FOREIGN KEY (IdResources) REFERENCES Resources(Id)
);
CREATE TABLE Pets (
    Id INT AUTO_INCREMENT PRIMARY KEY,
    IdPlayers INT NOT NULL, IdAnimals INT NOT NULL,
    UNIQUE (IdPlayers, IdAnimals),
    FOREIGN KEY (IdPlayers) REFERENCES Players(Id) ON DELETE CASCADE,
    FOREIGN KEY (IdAnimals) REFERENCES Animals(Id)
);
CREATE TABLE Loot (
    Id INT AUTO_INCREMENT PRIMARY KEY,
    IdPlayers INT NOT NULL, IdItems INT NOT NULL,
    Quantity INT NOT NULL DEFAULT 1,
    UNIQUE (IdPlayers, IdItems),
    FOREIGN KEY (IdPlayers) REFERENCES Players(Id) ON DELETE CASCADE,
    FOREIGN KEY (IdItems) REFERENCES Items(Id)
);
CREATE TABLE DeclinedJobs (
    Id INT AUTO_INCREMENT PRIMARY KEY,
    IdPlayers INT NOT NULL, Job VARCHAR(10) NOT NULL,
    UNIQUE (IdPlayers, Job),
    FOREIGN KEY (IdPlayers) REFERENCES Players(Id) ON DELETE CASCADE
);
CREATE INDEX IdxPlayersXp ON Players (Xp);

INSERT INTO Resources (Name) VALUES ('چوب'),('سنگ'),('غذا'),('پشم'),('گوشت');
INSERT INTO Animals (Name) VALUES ('rabbit'),('reindeer'),('fox'),('wolf'),('ox'),('bear');

DELIMITER $$
CREATE FUNCTION village_members(p_id INT) RETURNS INT READS SQL DATA
BEGIN
    RETURN (SELECT COUNT(*) FROM Players WHERE IdVillages = p_id);
END$$
CREATE FUNCTION current_energy(p_energy DOUBLE, p_at TIMESTAMP, p_max DOUBLE, p_rate DOUBLE)
RETURNS DOUBLE NO SQL
BEGIN
    RETURN LEAST(p_max, p_energy + TIMESTAMPDIFF(SECOND, p_at, NOW()) * p_rate / 60);
END$$

CREATE TRIGGER trg_capacity_insert BEFORE INSERT ON Players FOR EACH ROW
BEGIN
    IF NEW.IdVillages IS NOT NULL AND village_members(NEW.IdVillages) >=
       (SELECT Capacity FROM Villages WHERE Id = NEW.IdVillages) THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'ظرفیت دهکده پر است';
    END IF;
END$$
CREATE TRIGGER trg_capacity_update BEFORE UPDATE ON Players FOR EACH ROW
BEGIN
    IF NEW.IdVillages IS NOT NULL AND NOT (NEW.IdVillages <=> OLD.IdVillages)
       AND village_members(NEW.IdVillages) >=
           (SELECT Capacity FROM Villages WHERE Id = NEW.IdVillages) THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'ظرفیت دهکده پر است';
    END IF;
END$$
CREATE TRIGGER trg_warehouse_insert AFTER INSERT ON Warehouse FOR EACH ROW
BEGIN
    INSERT INTO WarehouseLog (IdWarehouse, OldQuantity, NewQuantity) VALUES (NEW.Id, 0, NEW.Quantity);
END$$
CREATE TRIGGER trg_warehouse_update AFTER UPDATE ON Warehouse FOR EACH ROW
BEGIN
    INSERT INTO WarehouseLog (IdWarehouse, OldQuantity, NewQuantity)
    VALUES (NEW.Id, OLD.Quantity, NEW.Quantity);
END$$

CREATE PROCEDURE register_player(IN p_user VARCHAR(30), IN p_nick VARCHAR(50), IN p_hash VARCHAR(255))
BEGIN
    INSERT INTO Players (Username, Nickname, PasswordHash) VALUES (p_user, p_nick, p_hash);
END$$
CREATE PROCEDURE create_village(IN p_name VARCHAR(50), IN p_user VARCHAR(30), IN p_admin BOOLEAN)
BEGIN
    IF NOT p_admin AND EXISTS (SELECT 1 FROM Villages WHERE village_members(Id) < Capacity) THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'هنوز دهکده‌ای با ظرفیت خالی وجود دارد';
    END IF;
    INSERT INTO Villages (Name, IdPlayers) SELECT p_name, Id FROM Players WHERE Username = p_user;
END$$
CREATE PROCEDURE join_village(IN p_user VARCHAR(30), IN p_village INT)
BEGIN
    DECLARE v_village, v_player, v_level, v_current INT;
    DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
    START TRANSACTION;
    SELECT Id INTO v_village FROM Villages WHERE Id = p_village FOR UPDATE;
    SELECT Id, Level, IdVillages INTO v_player, v_level, v_current
        FROM Players WHERE Username = p_user FOR UPDATE;
    IF v_village IS NULL OR v_player IS NULL OR v_level < 3 OR v_current IS NOT NULL THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'پیوستن ممکن نیست (پایه ۳ و بدون دهکده)';
    END IF;
    UPDATE Players SET IdVillages = v_village, IsOutlaw = FALSE WHERE Id = v_player;
    COMMIT;
END$$
CREATE PROCEDURE choose_outlaw(IN p_user VARCHAR(30))
BEGIN
    UPDATE Players SET IsOutlaw = TRUE
    WHERE Username = p_user AND Level >= 3 AND IdVillages IS NULL AND NOT IsOutlaw;
    IF ROW_COUNT() = 0 THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'این انتخاب اکنون ممکن نیست';
    END IF;
END$$
CREATE PROCEDURE donate_to_warehouse(IN p_user VARCHAR(30), IN p_resource VARCHAR(30), IN p_qty INT)
BEGIN
    DECLARE v_player, v_village, v_resource INT;
    DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
    START TRANSACTION;
    SELECT Id, IdVillages INTO v_player, v_village FROM Players WHERE Username = p_user FOR UPDATE;
    SELECT Id INTO v_resource FROM Resources WHERE Name = p_resource;
    IF v_village IS NULL OR v_resource IS NULL OR p_qty IS NULL OR p_qty <= 0 THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'درخواست نامعتبر است';
    END IF;
    UPDATE Inventory SET Quantity = Quantity - p_qty
        WHERE IdPlayers = v_player AND IdResources = v_resource AND Quantity >= p_qty;
    IF ROW_COUNT() = 0 THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'موجودی کافی نیست';
    END IF;
    INSERT INTO Warehouse (IdVillages, IdResources, Quantity) VALUES (v_village, v_resource, p_qty)
        ON DUPLICATE KEY UPDATE Quantity = Quantity + p_qty;
    INSERT INTO Contributions (IdPlayers, IdVillages, IdResources, Quantity)
        VALUES (v_player, v_village, v_resource, p_qty);
    UPDATE Players SET Xp = Xp + 10 WHERE Id = v_player;
    COMMIT;
END$$
CREATE PROCEDURE do_activity(IN p_user VARCHAR(30), IN p_resource VARCHAR(30),
                             IN p_cost DOUBLE, IN p_max DOUBLE, IN p_rate DOUBLE)
BEGIN
    DECLARE v_player, v_resource INT;
    DECLARE v_energy DOUBLE;
    DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
    START TRANSACTION;
    SELECT Id, current_energy(Energy, EnergyAt, p_max, p_rate) INTO v_player, v_energy
        FROM Players WHERE Username = p_user FOR UPDATE;
    SELECT Id INTO v_resource FROM Resources WHERE Name = p_resource;
    IF v_player IS NULL OR v_resource IS NULL OR v_energy < p_cost THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'انرژی کافی ندارید یا منبع نامعتبر است';
    END IF;
    INSERT INTO Inventory (IdPlayers, IdResources, Quantity) VALUES (v_player, v_resource, 5)
        ON DUPLICATE KEY UPDATE Quantity = Quantity + 5;
    UPDATE Players SET Xp = Xp + 20, Energy = v_energy - p_cost, EnergyAt = NOW() WHERE Id = v_player;
    COMMIT;
END$$
CREATE PROCEDURE save_hunt(IN p_user VARCHAR(30), IN p_cost DOUBLE, IN p_max DOUBLE,
                           IN p_rate DOUBLE, IN p_kind VARCHAR(4), IN p_name VARCHAR(40))
BEGIN
    DECLARE v_player INT;
    DECLARE v_energy DOUBLE;
    DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
    START TRANSACTION;
    SELECT Id, current_energy(Energy, EnergyAt, p_max, p_rate) INTO v_player, v_energy
        FROM Players WHERE Username = p_user FOR UPDATE;
    IF v_player IS NULL OR v_energy < p_cost THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'انرژی کافی ندارید';
    END IF;
    UPDATE Players SET Energy = v_energy - p_cost, EnergyAt = NOW() WHERE Id = v_player;
    IF p_kind = 'item' THEN
        INSERT IGNORE INTO Items (Name) VALUES (p_name);
        INSERT INTO Loot (IdPlayers, IdItems) SELECT v_player, Id FROM Items WHERE Name = p_name
            ON DUPLICATE KEY UPDATE Quantity = Quantity + 1;
    ELSEIF p_kind = 'pet' THEN
        INSERT IGNORE INTO Pets (IdPlayers, IdAnimals) SELECT v_player, Id FROM Animals WHERE Name = p_name;
    END IF;
    COMMIT;
END$$
CREATE PROCEDURE train_skill(IN p_user VARCHAR(30), IN p_skill VARCHAR(10),
                             IN p_cost DOUBLE, IN p_max DOUBLE, IN p_rate DOUBLE)
BEGIN
    UPDATE Players SET
        Strength  = Strength  + (p_skill = 'strength'),
        Dexterity = Dexterity + (p_skill = 'dexterity'),
        Knowledge = Knowledge + (p_skill = 'knowledge'),
        Stamina   = Stamina   + (p_skill = 'stamina'),
        Energy = current_energy(Energy, EnergyAt, p_max, p_rate) - p_cost,
        EnergyAt = NOW()
    WHERE Username = p_user AND current_energy(Energy, EnergyAt, p_max, p_rate) >= p_cost;
    IF ROW_COUNT() = 0 THEN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'انرژی کافی ندارید'; END IF;
END$$
CREATE PROCEDURE take_job(IN p_user VARCHAR(30), IN p_job VARCHAR(10), IN p_min INT)
BEGIN
    UPDATE Players SET Job = p_job WHERE Username = p_user AND Job IS NULL AND
        CASE p_job WHEN 'strength' THEN Strength WHEN 'dexterity' THEN Dexterity
                   WHEN 'knowledge' THEN Knowledge WHEN 'stamina' THEN Stamina END >= p_min;
    IF ROW_COUNT() = 0 THEN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'شرایط این شغل را ندارید'; END IF;
END$$
CREATE PROCEDURE decline_job(IN p_user VARCHAR(30), IN p_job VARCHAR(10))
BEGIN
    INSERT IGNORE INTO DeclinedJobs (IdPlayers, Job) SELECT Id, p_job FROM Players WHERE Username = p_user;
END$$
CREATE PROCEDURE set_gender(IN p_user VARCHAR(30), IN p_gender VARCHAR(6))
BEGIN
    UPDATE Players SET Gender = p_gender WHERE Username = p_user AND Gender IS NULL;
    IF ROW_COUNT() = 0 THEN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'انتخاب جنسیت ممکن نیست'; END IF;
END$$
CREATE PROCEDURE rename_player(IN p_user VARCHAR(30), IN p_nick VARCHAR(50))
BEGIN
    IF TRIM(p_nick) = '' THEN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'نام نمی‌تواند خالی باشد'; END IF;
    UPDATE Players SET Nickname = p_nick WHERE Username = p_user;
END$$
CREATE PROCEDURE delete_village(IN p_village INT)
BEGIN
    DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
    START TRANSACTION;
    UPDATE Players SET IdVillages = NULL WHERE IdVillages = p_village;
    DELETE FROM Warehouse WHERE IdVillages = p_village;
    DELETE FROM Contributions WHERE IdVillages = p_village;
    DELETE FROM Villages WHERE Id = p_village;
    COMMIT;
END$$
CREATE PROCEDURE delete_player(IN p_user VARCHAR(30))
BEGIN
    DELETE FROM Players WHERE Username = p_user AND Role <> 'admin';
    IF ROW_COUNT() = 0 THEN SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'بازیکن پیدا نشد یا ادمین است'; END IF;
END$$
DELIMITER ;

CREATE VIEW VillageList AS
SELECT Id, Name, Capacity, village_members(Id) AS Members FROM Villages;
