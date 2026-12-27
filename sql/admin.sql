SET NAMES utf8mb4;
USE village_game;
CREATE TABLE Messages (Id INT AUTO_INCREMENT PRIMARY KEY, Body VARCHAR(200) NOT NULL,
    CreatedAt TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE AdminLog (Id INT AUTO_INCREMENT PRIMARY KEY, Action VARCHAR(250) NOT NULL,
    CreatedAt TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE Buildings (Id INT AUTO_INCREMENT PRIMARY KEY, Name VARCHAR(40) NOT NULL UNIQUE,
    IdResources INT NOT NULL, Cost INT NOT NULL CHECK (Cost > 0),
    FOREIGN KEY (IdResources) REFERENCES Resources(Id));
CREATE TABLE VillageBuildings (Id INT AUTO_INCREMENT PRIMARY KEY,
    IdVillages INT NOT NULL, IdBuildings INT NOT NULL, UNIQUE (IdVillages, IdBuildings),
    FOREIGN KEY (IdVillages) REFERENCES Villages(Id) ON DELETE CASCADE,
    FOREIGN KEY (IdBuildings) REFERENCES Buildings(Id));

DELIMITER $$
CREATE TRIGGER trg_message_log AFTER INSERT ON Messages FOR EACH ROW
BEGIN
    INSERT INTO AdminLog (Action) VALUES (CONCAT('پیام همگانی: ', NEW.Body));
END$$

CREATE PROCEDURE admin_action(IN p_admin VARCHAR(30), IN p_action VARCHAR(10),
    IN p_a VARCHAR(200), IN p_b VARCHAR(40), IN p_n INT)
BEGIN
    DECLARE v_player, v_ref INT;
    IF NOT EXISTS (SELECT 1 FROM Players WHERE Username = p_admin AND Role = 'admin') THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'اجازه ندارید';
    END IF;
    SELECT Id INTO v_player FROM Players WHERE Username = p_a;
    IF p_action IN ('give','giveitem','energy','job') AND v_player IS NULL THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'بازیکن پیدا نشد';
    END IF;
    IF p_action IN ('give','giveitem','building') AND (p_n IS NULL OR p_n <= 0) THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'عدد باید مثبت باشد';
    END IF;
    IF p_action = 'give' THEN
        SELECT Id INTO v_ref FROM Resources WHERE Name = p_b;
        INSERT INTO Inventory (IdPlayers, IdResources, Quantity) VALUES (v_player, v_ref, p_n)
            ON DUPLICATE KEY UPDATE Quantity = Quantity + p_n;
    ELSEIF p_action = 'giveitem' THEN
        SELECT Id INTO v_ref FROM Items WHERE Name = p_b;
        INSERT INTO Loot (IdPlayers, IdItems, Quantity) VALUES (v_player, v_ref, p_n)
            ON DUPLICATE KEY UPDATE Quantity = Quantity + p_n;
    ELSEIF p_action = 'energy' THEN
        UPDATE Players SET Energy = 100, EnergyAt = NOW() WHERE Id = v_player;
    ELSEIF p_action = 'job' THEN
        IF p_b NOT IN ('strength','dexterity','knowledge','stamina') THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'شغل نامعتبر';
        END IF;
        UPDATE Players SET Job = p_b WHERE Id = v_player;
    ELSEIF p_action = 'message' THEN
        INSERT INTO Messages (Body) VALUES (p_a);
    ELSEIF p_action = 'item' THEN
        INSERT INTO Items (Name) VALUES (p_a);
    ELSEIF p_action = 'building' THEN
        SELECT Id INTO v_ref FROM Resources WHERE Name = p_b;
        INSERT INTO Buildings (Name, IdResources, Cost) VALUES (p_a, v_ref, p_n);
    END IF;
    IF p_action <> 'message' THEN
        INSERT INTO AdminLog (Action) VALUES (CONCAT_WS(' | ', p_admin, p_action, p_a, p_b, p_n));
    END IF;
END$$

CREATE PROCEDURE build(IN p_user VARCHAR(30), IN p_building INT)
BEGIN
    DECLARE v_village, v_resource, v_cost INT;
    DECLARE EXIT HANDLER FOR SQLEXCEPTION BEGIN ROLLBACK; RESIGNAL; END;
    START TRANSACTION;
    SELECT IdVillages INTO v_village FROM Players WHERE Username = p_user;
    SELECT IdResources, Cost INTO v_resource, v_cost FROM Buildings WHERE Id = p_building;
    UPDATE Warehouse SET Quantity = Quantity - v_cost
        WHERE IdVillages = v_village AND IdResources = v_resource AND Quantity >= v_cost;
    IF ROW_COUNT() = 0 THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'عضو دهکده نیستید یا انبار کافی نیست';
    END IF;
    INSERT INTO VillageBuildings (IdVillages, IdBuildings) VALUES (v_village, p_building);
    COMMIT;
END$$
DELIMITER ;
