// SPDX-License-Identifier: MIT
pragma solidity ^0.8.27;

/**
 * @title PipeEscrow
 * @notice Reusable escrow contract for payment pipes
 * @dev Each pipe creates/reuses one escrow between consumer and provider
 * 
 * Lifecycle:
 * 1. initialize() - Set consumer and provider (once)
 * 2. open()       - Deposit funds, start new session
 * 3. deduct()     - Provider deducts costs in real-time
 * 4. close()      - Settle and refund, ready for reopen
 */
contract PipeEscrow {
    // Immutable parties
    address public consumer;
    address public provider;
    
    // Session state (reset on each open/close)
    uint256 public deposited;
    uint256 public consumed;
    uint256 public ratePerUnit;
    bool public isOpen;
    
    // Events
    event PipeInitialized(address indexed consumer, address indexed provider);
    event PipeOpened(uint256 deposited, uint256 ratePerUnit);
    event UnitsConsumed(uint256 units, uint256 cost, uint256 totalConsumed);
    event PipeClosed(uint256 consumed, uint256 refunded);
    
    // Modifiers
    modifier onlyConsumer() {
        require(msg.sender == consumer, "Only consumer");
        _;
    }
    
    modifier onlyProvider() {
        require(msg.sender == provider, "Only provider");
        _;
    }
    
    modifier onlyParties() {
        require(msg.sender == consumer || msg.sender == provider, "Only parties");
        _;
    }
    
    modifier whenOpen() {
        require(isOpen, "Pipe not open");
        _;
    }
    
    modifier whenClosed() {
        require(!isOpen, "Pipe is open");
        _;
    }
    
    /**
     * @notice Initialize the pipe (called once by factory)
     * @param _consumer The address that will consume the service
     * @param _provider The address that will provide the service
     */
    function initialize(address _consumer, address _provider) external {
        require(consumer == address(0), "Already initialized");
        require(_consumer != address(0), "Invalid consumer");
        require(_provider != address(0), "Invalid provider");
        
        consumer = _consumer;
        provider = _provider;
        
        emit PipeInitialized(consumer, provider);
    }
    
    /**
     * @notice Open a new session with deposit
     * @param _ratePerUnit Cost per unit in wei (e.g., per token, per byte)
     */
    function open(uint256 _ratePerUnit) external payable onlyConsumer whenClosed {
        require(msg.value > 0, "Deposit required");
        require(_ratePerUnit > 0, "Rate required");
        
        deposited = msg.value;
        consumed = 0;
        ratePerUnit = _ratePerUnit;
        isOpen = true;
        
        emit PipeOpened(deposited, ratePerUnit);
    }
    
    /**
     * @notice Deduct cost for consumed units
     * @param units Number of units consumed (e.g., tokens, bytes)
     */
    function deduct(uint256 units) external onlyProvider whenOpen {
        uint256 cost = units * ratePerUnit;
        require(deposited >= consumed + cost, "Insufficient funds");
        
        consumed += cost;
        
        emit UnitsConsumed(units, cost, consumed);
        
        // Auto-close if depleted
        if (deposited - consumed < ratePerUnit) {
            _settle();
        }
    }
    
    /**
     * @notice Close the pipe and settle payments
     */
    function close() external onlyParties whenOpen {
        _settle();
    }
    
    /**
     * @dev Internal settlement logic
     */
    function _settle() private {
        uint256 refund = deposited - consumed;
        
        // Transfer consumed to provider
        if (consumed > 0) {
            (bool successProvider, ) = provider.call{value: consumed}("");
            require(successProvider, "Provider transfer failed");
        }
        
        // Refund remaining to consumer
        if (refund > 0) {
            (bool successConsumer, ) = consumer.call{value: refund}("");
            require(successConsumer, "Consumer refund failed");
        }
        
        emit PipeClosed(consumed, refund);
        
        // Reset for reuse
        isOpen = false;
        deposited = 0;
        consumed = 0;
        ratePerUnit = 0;
    }
    
    /**
     * @notice Get remaining balance
     */
    function balance() external view returns (uint256) {
        if (!isOpen) return 0;
        return deposited - consumed;
    }
    
    /**
     * @notice Check if pipe is active and has sufficient funds
     */
    function canDeduct(uint256 units) external view returns (bool) {
        if (!isOpen) return false;
        uint256 cost = units * ratePerUnit;
        return deposited >= consumed + cost;
    }
}

